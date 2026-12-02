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

数え方は `extract_ja.py` と同じである。型ごとに、それを使う所有者（リポジトリの所有者か記事の著者）を
数え、そのドキュメントタイプの所有者の SHARE_MIN 以上かつ OWNERS_MIN 人以上が使う型を残す。
複製された文書を1と数えるために、型を持つ文の種類も数えて、所有者の数と文の種類の数の小さい方を使う。
翻訳された文書は対象にしない。

出力は、ドキュメントタイプごとに、そのタイプに特徴的な型（lift の大きい順）である。
lift は、そのドキュメントタイプでの所有者の割合を、ほかのドキュメントタイプ全体での割合で割った値である。
どのドキュメントタイプにも共通する型は、`common` として別に出力する。

使い方:
  cargo build --release --features lindera-unidic --example sentence_tokens
  python3 -I research/phrases/frames_ja.py <出力する TOML> <タイプ>=<ディレクトリ>[,<ディレクトリ>...] ...
"""

import collections
import pathlib
import re
import subprocess
import sys

BINARY = "target/release/examples/sentence_tokens"
MAX_CLAUSES = 3
MAX_TAIL = 7
SHARE_MIN = 0.08
OWNERS_MIN = 5
LIFT_MIN = 1.3
COMMON_SHARE = 0.30
TOP = 25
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
    last = tokens[cut - 1]
    # サ変の名詞に続く「する」は機能語として残っているため、名詞の側には何も足さない。
    link = ""
    if last.pos1 == "動詞":
        link = verb_stem(last.cform, tail[0].lemma if tail else "")
    elif last.pos1 == "形容詞":
        link = adjective_stem(last.cform)
    elif not tail:
        link = "（体言止め）" if final else ""
    return "〜" + link + "".join(surface_of(t) for t in tail)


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
        frame = frame_of(parse(fields[1]))
        if frame:
            users[frame].add(owner)
            kinds[frame].add(fields[1])
    for frame, who in users.items():
        if len(kinds[frame]) < len(who):
            users[frame] = set(sorted(who)[:len(kinds[frame])])
    return owners_all, users


def main(argv):
    out_path = pathlib.Path(argv[0])
    groups = {}
    for arg in argv[1:]:
        label, _, dirs = arg.partition("=")
        groups[label] = collect(dirs.split(","))
    lines = ["# research/phrases/frames_ja.py が出力した。手で編集しない。",
             "# `〜` は、具体的な語句を置き換えた箇所である。",
             "# share は、そのドキュメントタイプの所有者のうち、この型を使う所有者の割合である。",
             "# lift は share を、ほかのドキュメントタイプ全体での割合で割った値である。", ""]
    common = None
    for label, (owners_all, users) in groups.items():
        total = len(owners_all)
        rest_total = sum(len(o) for other, (o, _) in groups.items() if other != label)
        kept = []
        wide = set()
        for frame, who in users.items():
            n = len(who)
            if n >= OWNERS_MIN and n / total >= COMMON_SHARE:
                wide.add(frame)
            if n < OWNERS_MIN or n / total < SHARE_MIN:
                continue
            rest = sum(len(u.get(frame, ())) for other, (_, u) in groups.items() if other != label)
            lift = (n / total) / max(rest / max(rest_total, 1), 0.5 / max(rest_total, 1))
            if lift >= LIFT_MIN:
                kept.append((frame, n / total, lift, n))
        common = wide if common is None else common & wide
        for frame, share, lift, n in sorted(kept, key=lambda k: (-k[2], -k[1]))[:TOP]:
            lines += ["[[frame]]", f'doctype = "{label}"', f'text = "{frame}"',
                      f"share = {share:.3f}", f"lift = {lift:.2f}", f"owners = {n}", ""]
        print(f"{label}: 所有者 {total}、型 {len(kept)} 件", file=sys.stderr)
    for frame in sorted(common or ()):
        lines += ["[[frame]]", 'doctype = "common"', f'text = "{frame}"', ""]
    out_path.write_text("\n".join(lines), encoding="utf-8")


if __name__ == "__main__":
    main(sys.argv[1:])
