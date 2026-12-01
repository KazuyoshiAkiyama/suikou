"""fetch_snowball_ja.py の出力から、所有者ごとの件数に上限を設けた標本を作る。

所有者ごとの文書の数は大きく偏る。上限が無いと、文書の多い所有者の書き方が発火率を支配する。
種別ごとに、1つの所有者から PER_OWNER 件までを、経路の順に等間隔で選ぶ。

経路に `posts` を含む文書は、ブログの記事として `posts` へ分ける。種別 `docs` と `design` の
中にブログの記事が混ざるためである。経路の語から決めた `design` は、設計文書ではない文書を
含むため、標本には入れない。設計文書の計測には fetch_pre_llm_ja.py の出力を使う。

使い方: python3 -I sample_snowball.py <fetch_snowball_ja.py の出力先> <標本の出力先>
"""

import collections
import csv
import pathlib
import shutil
import sys

PER_OWNER = 15


def main(argv):
    src, out = pathlib.Path(argv[0]), pathlib.Path(argv[1])
    if out.exists():
        shutil.rmtree(out)
    groups = collections.defaultdict(lambda: collections.defaultdict(list))
    with (src / "provenance.tsv").open(encoding="utf-8") as f:
        for row in csv.DictReader(f, delimiter="\t"):
            kind = row["kind"]
            name = f"{row['repo'].replace('/', '__')}__{row['path'].replace('/', '_')}"[:200]
            if not name.endswith(".md"):
                name += ".md"
            if "posts" in row["path"].lower():
                group = "posts"
            elif kind == "design":
                continue
            else:
                group = kind
            groups[group][row["repo"].split("/")[0]].append(src / kind / name)
    for group, owners in sorted(groups.items()):
        dest = out / group
        dest.mkdir(parents=True)
        count = 0
        for files in owners.values():
            files.sort()
            step = max(1, -(-len(files) // PER_OWNER))
            for p in files[::step][:PER_OWNER]:
                if p.exists():
                    shutil.copy(p, dest / p.name)
                    count += 1
        print(f"{group}: 所有者 {len(owners)}、文書 {count} 件")


if __name__ == "__main__":
    main(sys.argv[1:])
