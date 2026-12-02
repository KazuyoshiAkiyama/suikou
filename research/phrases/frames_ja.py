"""ドキュメントタイプごとに、人間の文書でよく使われる日本語の文の型を取り出す。

文の型は、具体的な語句を `〜` に置き換えて、文の骨組みだけを残したものである。
「tsubame は、ログをローテーションする CLI である。」は「〜は、〜である。」になり、
「設定を省略した場合は、既定の値が使われます。」は「〜した場合は、〜されます。」になる。
一から文を書くときと、書いた文を手直しするときに、書き方の例として使う。

`extract_ja.py` は文末と文頭の文字の並びを切り出していた。その方法では「サポートしていません」
のように文書の内容が残り、文の組み立ては分からなかった。

形態素は `crates/suikou-core/examples/sentence_tokens.rs` の出力を使う。骨組みの取り出し方は
次のとおりである。

1. 文を読点で節に分ける。
2. 節ごとに、末尾に連なる機能語（助詞、助動詞、形式名詞、「する」「ある」「できる」などの動詞）を
   残して、それより前を `〜` に置き換える。節の全体が機能語と接続の語だけなら、そのまま残す
   （「そのため、」「この場合は、」）。
3. `〜` の末尾が動詞か形容詞のときは、活用形を「する」「い」の形で示す（「〜して」「〜しない」「〜ければ」）。
   内容のある動詞は語ごとに形が違うため、「する」で代表させる。
4. 節を読点で繋いで、文の型とする。節が MAX_CLAUSES を超える文は対象にしない。
5. 文の全体の型（sentence）に加えて、文末でない節（link）と最後の節（end）を別々に数える。
   「〜する場合は、〜してください。」は、つなぎ方の「〜する場合は、」と文末の「〜してください。」に分かれる。
   文の全体の型は組み合わせの数だけ分かれるため、著者の少ないコーパスでは数が足りない。

数え方は `extract_ja.py` と同じである。型ごとに、それを使う所有者（リポジトリの所有者か記事の著者）を
数える。複製された文書を1と数えるために、型を持つ文の種類も数えて、所有者の数と文の種類の数の
小さい方を使う。翻訳された文書は対象にしない。

出力は、いずれかのドキュメントタイプで所有者の SHARE_MIN 以上かつ OWNERS_MIN 人以上が使う型である。
型ごとに、ドキュメントタイプごとの所有者の割合を `share.<タイプ>` に書く。OWNERS_MIN 人に届かない
ドキュメントタイプの割合は書かない。ドキュメントタイプに特徴的な型だけを選ぶことはしない。
どのドキュメントタイプでも使われる型が、書き方の例としては最も役に立つためである。

この一覧は型と使われ方の計測であり、例文を含まない。`crates/suikou-core/data/phrases.toml` が、
この一覧の型に、役割の説明と例文を添えて同梱する。

環境変数 `FRAMES_SAMPLES` に経路を渡すと、型ごとに元の文を3つまで書き出す。型の役割を人が読んで
確かめるための出力であり、コーパスの文を含むためリポジトリには置かない。

使い方:
  cargo build --release --features lindera-unidic --example sentence_tokens
  python3 -I research/phrases/frames_ja.py <出力する TOML> <タイプ>=<ディレクトリ>[,<ディレクトリ>...] ...
"""

import collections
import os
import pathlib
import re
import subprocess
import sys

BINARY = "target/release/examples/sentence_tokens"
MAX_CLAUSES = 3
MAX_TAIL = 7
SHARE_MIN = 0.08
OWNERS_MIN = 5
FORMAL = {"こと", "もの", "ため", "場合", "とき", "際", "よう", "はず", "わけ", "ところ", "必要", "可能", "後", "前"}
LIGHT = {"為る", "有る", "居る", "成る", "出来る", "下さる", "頂く"}
FUNCTION_POS = {"助詞", "助動詞", "接続詞", "連体詞", "代名詞"}
TRANSLATED = re.compile(r"ja-JP|l10n|i18n|translat|docs\.scala-lang|vuejs-jp|-ja__|_ja_docs|site_ja_", re.I)
JAPANESE = re.compile(r"[ぁ-んァ-ヶー一-鿿]")

Token = collections.namedtuple("Token", "surface pos1 pos2 cform lemma")


def parse(cell):
    out = []
    for item in cell.split(" "):
        parts = item.split("/")
        if len(parts) == 5:
            out.append(Token(*parts))
    return out


def is_function(tokens, i):
    t = tokens[i]
    if t.pos1 in FUNCTION_POS:
        return True
    if t.pos1 == "名詞" and (t.surface in FORMAL or t.lemma in FORMAL):
        return True
    if t.pos1 == "動詞":
        if t.lemma in LIGHT:
            return True
        # 「〜してみる」「〜しておく」の補助動詞。
        if t.pos2 == "非自立可能" and i > 0 and tokens[i - 1].surface in ("て", "で"):
            return True
    if t.pos1 == "形容詞" and t.lemma == "無い":
        return True
    return False


def verb_stem(cform, following):
    """内容のある動詞を「する」で代表させたときの、活用した形を返す。"""
    if cform.startswith("連用形"):
        return "し"
    if cform.startswith("未然形"):
        return "さ" if following in ("れる", "せる", "られる") else "し"
    if cform.startswith("仮定形"):
        return "すれ"
    if cform.startswith("命令形"):
        return "しろ"
    if cform.startswith("意志推量形"):
        return "しよ"
    return "する"


def adjective_stem(cform):
    if cform.startswith("連用形"):
        return "く"
    if cform.startswith("仮定形"):
        return "けれ"
    return "い"


def surface_of(t):
    # 「読んで」の「で」と「読んだ」の「だ」は、音便で濁った「て」と「た」である。
    if t.pos2 == "接続助詞" and t.surface == "で":
        return "て"
    if t.pos1 == "助動詞" and t.lemma == "た" and t.surface == "だ":
        return "た"
    return t.surface


def clause_frame(tokens, final):
    if not tokens:
        return None
    functions = [is_function(tokens, i) for i in range(len(tokens))]
    if all(functions):
        return "".join(t.surface for t in tokens)
    cut = len(tokens)
    while cut > 0 and functions[cut - 1]:
        cut -= 1
    tail = tokens[cut:]
    if len(tail) > MAX_TAIL:
        return None
    # 節の先頭の接続詞は、前の文との関係を表すため残す（「しかし〜」「また〜」）。
    head = tokens[0].surface if tokens[0].pos1 == "接続詞" and cut > 1 else ""
    last = tokens[cut - 1]
    # サ変の名詞に続く「する」は機能語として残っているため、名詞の側には何も足さない。
    link = ""
    rest = "".join(surface_of(t) for t in tail)
    following = tail[0].lemma if tail else ""
    if last.pos1 == "動詞" and following in ("為る", "下さる"):
        # 「お願いします」「お待ちください」は、連用形に「する」「ください」が続く。
        link = ""
    elif last.pos1 == "動詞":
        link = verb_stem(last.cform, following)
        if following == "られる" and rest.startswith("ら"):
            # 一段動詞の「見られる」は、「する」で代表させると「される」になる。
            rest = rest[1:]
        elif following == "ず" and last.cform.startswith("未然形"):
            link = "せ"
    elif last.pos1 == "形容詞":
        link = adjective_stem(last.cform)
    elif not tail:
        link = "（体言止め）" if final else ""
    return head + "〜" + link + rest


def frame_of(tokens):
    # 記号の多い文は、Markdown の記法の残りである。
    if sum(1 for t in tokens if t.pos1 in ("記号", "補助記号") and t.surface != "、") > 2:
        return None
    if sum(1 for t in tokens if JAPANESE.search(t.surface)) < len(tokens) * 0.6:
        return None
    clauses = [[]]
    for t in tokens:
        if t.surface == "、":
            clauses.append([])
        else:
            clauses[-1].append(t)
    if len(clauses) > MAX_CLAUSES or not clauses[-1]:
        return None
    parts = []
    for n, clause in enumerate(clauses):
        part = clause_frame(clause, n == len(clauses) - 1)
        if part is None:
            return None
        # 「A、B、C を」のような並列は1つの `〜` にまとめる。
        if part == "〜" and n < len(clauses) - 1:
            continue
        parts.append(part)
    return parts


def text_of(parts):
    return "、".join(parts) + "。"


def owner_of(path):
    name = pathlib.Path(path).name
    return name.split("__")[0] if "__" in name else name


def collect(dirs):
    out = subprocess.run([BINARY, *dirs], capture_output=True, text=True, check=True).stdout
    owners_all = set()
    users = collections.defaultdict(set)
    kinds = collections.defaultdict(set)
    for line in out.split("\n"):
        fields = line.split("\t")
        if len(fields) != 2 or TRANSLATED.search(fields[0]):
            continue
        owner = owner_of(fields[0])
        owners_all.add(owner)
        tokens = parse(fields[1])
        parts = frame_of(tokens)
        if not parts:
            continue
        sentence = "".join(t.surface for t in tokens)
        # 文の全体の型に加えて、節のつなぎ方（文末でない節）と文末（最後の節）を別々に数える。
        # 文の全体の型は組み合わせの数だけ分かれるため、著者の少ないコーパスでは数が足りない。
        keys = {("sentence", text_of(parts)), ("end", parts[-1] + "。")}
        keys |= {("link", part + "、") for part in parts[:-1]}
        for key in keys:
            users[key].add(owner)
            kinds[key].add(sentence)
    counts = {frame: min(len(who), len(kinds[frame])) for frame, who in users.items()}
    return len(owners_all), counts, kinds


def main(argv):
    out_path = pathlib.Path(argv[0])
    groups = {}
    for arg in argv[1:]:
        label, _, dirs = arg.partition("=")
        groups[label] = collect(dirs.split(","))
        print(f"{label}: 所有者 {groups[label][0]}", file=sys.stderr)
    frames = set()
    for total, counts, _ in groups.values():
        frames |= {f for f, n in counts.items() if n >= OWNERS_MIN and n / total >= SHARE_MIN}
    lines = ["# research/phrases/frames_ja.py が出力した。手で編集しない。",
             "# `〜` は、具体的な語句を置き換えた箇所である。",
             "# kind は、sentence が文の全体の型、link が文末でない節（つなぎ方）、end が最後の節（文末）である。",
             "# share.<タイプ> は、そのドキュメントタイプの所有者のうち、この型を使う所有者の割合である。",
             "# 所有者の数: " + "、".join(f"{label} {g[0]}" for label, g in groups.items()), ""]

    def best(frame):
        return max(g[1].get(frame, 0) / g[0] for g in groups.values())

    for frame in sorted(frames, key=lambda f: (f[0], -best(f), f)):
        lines += ["[[frame]]", f'kind = "{frame[0]}"', f'text = "{frame[1]}"']
        for label, (total, counts, _) in groups.items():
            n = counts.get(frame, 0)
            if n >= OWNERS_MIN:
                lines.append(f"share.{label} = {n / total:.3f}")
        lines.append("")
    out_path.write_text("\n".join(lines), encoding="utf-8")
    print(f"型 {len(frames)} 件", file=sys.stderr)
    samples = os.environ.get("FRAMES_SAMPLES")
    if samples:
        with open(samples, "w", encoding="utf-8") as f:
            for frame in sorted(frames, key=lambda fr: (fr[0], -best(fr), fr)):
                f.write(f"{frame[0]} {frame[1]}\n")
                for label, (_, _, kinds) in groups.items():
                    for sentence in sorted(kinds.get(frame, ()))[:3]:
                        f.write(f"  [{label}] {sentence}。\n")


if __name__ == "__main__":
    main(sys.argv[1:])
