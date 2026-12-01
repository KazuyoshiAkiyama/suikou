"""sample_snowball.py が作った `docs` のサンプルを、文書の種類ごとに分ける。

ドキュメントタイプを宣言しない文書のサンプルは、種類の違う文書を含む。既定の閾値での
発火率が高い原因が、閾値にあるのか、文書の種類にあるのかを区別するために、
リポジトリの名前と経路に含まれる語から種類を決める。語は上から順に照合する。

- article: 記事。ブログ、ニュースの要約、雑誌、アドベントカレンダー
- notes: 個人の覚え書き。日記、読書の記録、学習の記録
- training: 教材と解説書。研修、ハンズオン、教科書、ガイド
- product: 上のどれでもない文書。製品やライブラリの説明、仕様、運用の文書

語による分類は粗い。種類ごとの傾向を見るための区分であり、個々の文書の種類を保証しない。

使い方: python3 -I split_snowball_docs.py <docs のサンプル> <出力先>
"""

import collections
import pathlib
import shutil
import sys

KINDS = [
    ("article", ["blog", "zenn", "advent", "jser", "rubima", "posts", "magazine", "news"]),
    ("notes", ["diary", "til", "reading-record", "memo", "note", "katapedia", "algorithms", "practice",
               "study", "learning"]),
    ("training", ["training", "textbook", "intern", "bootcamp", "handson", "hands-on", "lecture", "book",
                  "guide", "introduction", "primer", "tutorial", "workshop", "seminar", "course",
                  "template", "standards", "styleguide", "ladder"]),
]


def kind_of(name):
    low = name.lower()
    for kind, words in KINDS:
        if any(w in low for w in words):
            return kind
    return "product"


def main(argv):
    src, out = pathlib.Path(argv[0]), pathlib.Path(argv[1])
    if out.exists():
        shutil.rmtree(out)
    repos = collections.defaultdict(set)
    count = collections.Counter()
    for p in sorted(src.glob("*.md")):
        kind = kind_of(p.name)
        (out / kind).mkdir(parents=True, exist_ok=True)
        shutil.copy(p, out / kind / p.name)
        count[kind] += 1
        repos[kind].add("/".join(p.name.split("__")[:2]))
    for kind, n in sorted(count.items()):
        print(f"{kind}: 文書 {n} 件、リポジトリ {len(repos[kind])} 件")


if __name__ == "__main__":
    main(sys.argv[1:])
