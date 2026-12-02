"""ドキュメントタイプごとに、人間の文書でよく使われる日本語の言い回しを取り出す。

対象は、文末の表現と、文頭から最初の読点までの表現である。文末の表現は
「〜を実行してください」のような述語の型を、文頭の表現は「そのため、」のような文のつなぎ方を表す。

形態素の境界で切るために、`crates/suikou-core/examples/phrase_tails.rs` の出力を集計する。
文字の並びだけで切ると、「持ちます」の一部である「ちます」のような断片が候補に混ざる。

取り出し方は次のとおりである。

1. `phrase_tails` が、句点で終わる文の末尾の形態素と、文頭から読点までの形態素を出力する。
2. 文末の表現は、末尾の 2 個から TAIL_MAX 個の形態素の並びを候補にする。述語（動詞、形容詞、
   助動詞）を含み、先頭が名詞、動詞、形容詞、形状詞、接頭辞、格助詞のいずれかである並びに限る。
   接頭辞の直後から始まる並び（「ご了承ください」の「了承ください」）と、「て」の直後の動詞から
   始まる並び（「してみました」の「みました」）は、表現の途中であるため候補にしない。
   文頭の表現は、助詞から始まるものを候補にしない。インラインコードを除いた跡に残る断片である。
3. 候補ごとに、それを使う所有者（リポジトリの所有者か記事の著者）の数を数える。
   文書の数ではなく所有者の数で数えるのは、同じ著者の口癖と、複製された文書を1と数えるためである。
4. ドキュメントタイプごとに、所有者の SHARE_MIN 以上かつ OWNERS_MIN 人以上が使う候補を残す。
5. 形態素を1個前へ伸ばしても所有者の数がほとんど減らない候補は、長い候補の一部として除外する。
6. いずれかのドキュメントタイプで条件を満たした候補を、ドキュメントタイプごとの所有者の割合と
   ともに出力する。ドキュメントタイプに特徴的な候補だけを選ぶことはしない。「を参照してください」の
   ように、どのドキュメントタイプでも使われる慣用の表現が、書き方の例として役に立つためである。

翻訳された文書は対象にしない。翻訳の文体を言い回しとして貯めないためである。
経路に翻訳を示す語がある文書を除外する。フォークによる複製を1と数えるため、
所有者を除いた経路が同じ文書は、最初の1件だけを使う。

個別の文書の文を写すことを避けるため、候補は TAIL_MAX 個の形態素までとし、
複数の所有者に共通する表現だけを出力する。

使い方:
  cargo build --release --features lindera-unidic --example phrase_tails
  python3 -I research/phrases/extract_ja.py <出力する TOML> <タイプ>=<ディレクトリ>[,<ディレクトリ>...] ...
"""

import collections
import pathlib
import re
import subprocess
import sys

BINARY = "target/release/examples/phrase_tails"
TAIL_MAX = 7
SHARE_MIN = 0.05
OWNERS_MIN = 5
ABSORB = 0.85
PREDICATE = {"動詞", "形容詞", "助動詞"}
FIRST = {"名詞", "動詞", "形容詞", "形状詞", "接頭辞"}
CASE = {"を", "が", "に", "で", "と", "は", "も", "へ", "から", "より", "の"}
TRANSLATED = re.compile(r"ja-JP|l10n|i18n|translat|docs\.scala-lang|vuejs-jp|-ja__|_ja_docs|site_ja_", re.I)
PLAIN = re.compile(r"[ぁ-んァ-ヶー一-鿿]+")


def owner_of(path):
    name = pathlib.Path(path).name
    return name.split("__")[0] if "__" in name else name


def parse(cell):
    out = []
    for item in cell.split(" "):
        surface, _, pos = item.rpartition("/")
        out.append((surface, pos))
    return out


def tail_candidates(tokens):
    found = set()
    for n in range(2, min(TAIL_MAX, len(tokens)) + 1):
        part = tokens[-n:]
        first_surface, first_pos = part[0]
        if not (first_pos in FIRST or (first_pos == "助詞" and first_surface in CASE)):
            continue
        if not any(pos in PREDICATE for _, pos in part):
            continue
        if len(tokens) > n:
            before_surface, before_pos = tokens[-n - 1]
            if before_pos == "接頭辞" or (first_pos == "動詞" and before_surface in ("て", "で")):
                continue
        text = "".join(s for s, _ in part)
        if PLAIN.fullmatch(text) and re.search(r"[ぁ-ん]", text):
            found.add((n, text))
    return found


def collect(dirs):
    out = subprocess.run([BINARY, *dirs], capture_output=True, text=True, check=True).stdout
    owners_all = set()
    users = collections.defaultdict(set)
    parents = {}
    # str.splitlines は U+2028 のような文字でも行を分けるため、改行だけで分ける。
    copies = {}
    for line in out.split("\n"):
        fields = line.split("\t")
        if len(fields) != 3:
            continue
        path, kind, cell = fields
        if TRANSLATED.search(path):
            continue
        owner = owner_of(path)
        rest_of_name = pathlib.Path(path).name.partition("__")[2]
        if rest_of_name and copies.setdefault(rest_of_name, owner) != owner:
            continue
        owners_all.add(owner)
        tokens = parse(cell)
        if kind == "T":
            for n, text in tail_candidates(tokens):
                users[("tail", text)].add(owner)
                # 形態素を1個前へ伸ばした候補を覚えておく。
                longer = "".join(s for s, _ in tokens[-(n + 1):]) if len(tokens) > n else None
                if longer:
                    parents.setdefault(("tail", text), set()).add(longer)
        else:
            text = "".join(s for s, _ in tokens)
            if PLAIN.fullmatch(text) and tokens[0][1] != "助詞":
                users[("head", text + "、")].add(owner)
    return owners_all, users, parents


def main(argv):
    out_path = pathlib.Path(argv[0])
    groups = {}
    for arg in argv[1:]:
        label, _, dirs = arg.partition("=")
        groups[label] = collect(dirs.split(","))
        print(f"{label}: 所有者 {len(groups[label][0])}", file=sys.stderr)

    def count(label, key):
        owners_all, users, parents = groups[label]
        n = len(users.get(key, ()))
        if key[0] == "tail":
            longest = max((len(users.get(("tail", p), ())) for p in parents.get(key, ())), default=0)
            if longest >= n * ABSORB:
                return 0
        return n

    keys = set()
    for label, (owners_all, users, _) in groups.items():
        total = len(owners_all)
        keys |= {k for k in users if count(label, k) >= OWNERS_MIN and count(label, k) / total >= SHARE_MIN}

    def best(key):
        return max(len(g[1].get(key, ())) / len(g[0]) for g in groups.values())

    lines = ["# research/phrases/extract_ja.py が出力した。手で編集しない。",
             "# kind は、tail が文末の表現、head が文頭から読点までの表現である。",
             "# share.<タイプ> は、そのドキュメントタイプの所有者のうち、この表現を使う所有者の割合である。",
             "# 所有者の数: " + "、".join(f"{label} {len(g[0])}" for label, g in groups.items()), ""]
    for key in sorted(keys, key=lambda k: (k[0], -best(k), k)):
        lines += ["[[phrase]]", f'kind = "{key[0]}"', f'text = "{key[1]}"']
        for label, (owners_all, users, _) in groups.items():
            n = len(users.get(key, ()))
            if n >= OWNERS_MIN:
                lines.append(f"share.{label} = {n / len(owners_all):.3f}")
        lines.append("")
    out_path.write_text("\n".join(lines), encoding="utf-8")
    print(f"表現 {len(keys)} 件", file=sys.stderr)


if __name__ == "__main__":
    main(sys.argv[1:])
