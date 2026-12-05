"""AI の文書に偏って現れる漢字だけの名詞を、人間の文書と比べて取り出す。

入力は `sentence_tokens` の例が出力する TSV である。名詞は題材に左右されるため、出現数ではなく、
その名詞を使う所有者の割合で比べる。対象は、表層が漢字だけで2文字以上の普通名詞である。

出力する条件は、AI の所有者のうち MIN_AI_SHARE 以上が使い、その割合が人間の所有者の割合の
MIN_RATIO 倍以上であることである。人間の所有者が1人も使わない名詞は、倍率を inf と書く。

使い方:
  python3 -I research/lexshift/compressed_nouns.py <人間の TSV>[,...] <AI の TSV>[,...]
"""
import collections
import pathlib
import re
import sys

MIN_AI_SHARE = 0.04
MIN_RATIO = 10.0
KANJI = re.compile(r"^[一-鿿々]{2,}$")


def read(paths):
    users = collections.defaultdict(set)
    counts = collections.Counter()
    owners = set()
    for path in paths.split(","):
        with open(path, encoding="utf-8") as f:
            for line in f:
                name, _, tokens = line.rstrip("\n").partition("\t")
                if not tokens:
                    continue
                owner = pathlib.PurePath(name).parent.name + "/" + pathlib.PurePath(name).name.split("__")[0]
                owners.add(owner)
                for token in tokens.split(" "):
                    cells = token.split("/")
                    if len(cells) >= 3 and cells[1] == "名詞" and cells[2] == "普通名詞" and KANJI.match(cells[0]):
                        users[cells[0]].add(owner)
                        counts[cells[0]] += 1
    return users, counts, len(owners)


def main(argv):
    human, human_counts, human_owners = read(argv[0])
    ai, ai_counts, ai_owners = read(argv[1])
    print(f"所有者: 人間 {human_owners}、AI {ai_owners}")
    print("名詞\tAI の所有者\tAI の割合\tAI の回数\t人間の所有者\t人間の割合\t人間の回数\t倍率")
    rows = []
    for noun, who in ai.items():
        ai_share = len(who) / ai_owners
        human_share = len(human.get(noun, ())) / human_owners
        ratio = ai_share / human_share if human_share else float("inf")
        if ai_share >= MIN_AI_SHARE and ratio >= MIN_RATIO:
            rows.append((ratio, len(who), noun, ai_share, human_share))
    for ratio, n, noun, ai_share, human_share in sorted(rows, reverse=True):
        print(f"{noun}\t{n}\t{ai_share:.1%}\t{ai_counts[noun]}\t{len(human.get(noun, ()))}\t{human_share:.2%}\t{human_counts[noun]}\t{ratio:.0f}")


if __name__ == "__main__":
    main(sys.argv[1:])
