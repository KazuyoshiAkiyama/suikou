"""AI の英語の文書に偏って現れる単語と2語の連なりを、人間の技術文書と比べて取り出す。

コードブロックとインラインコードは除外し、小文字にそろえて数える。固有の題材に左右される語を除くために、
AI の所有者のうち MIN_OWNER_SHARE 以上が使う形だけを出力する。

出力する条件は、AI の文書での出現数が MIN_COUNT 以上で、10 万語あたりの出現数が人間の文書の
MIN_RATIO 倍以上であることである。

使い方: python3 -I research/lexshift/colloquial_en.py <人間のディレクトリ> <AI のディレクトリ>
"""
import collections
import pathlib
import re
import sys

FENCE = re.compile(r"^\s*(```|~~~)")
INLINE = re.compile(r"`[^`]*`|<[^>]+>|\[([^\]]*)\]\([^)]*\)|https?://\S+")
WORD = re.compile(r"[a-z]+(?:'[a-z]+)?")
MIN_COUNT = 40
MIN_OWNER_SHARE = 0.25
MIN_RATIO = 3.0


def sentences(path):
    fenced = False
    for line in path.read_text(encoding="utf-8", errors="replace").split("\n"):
        if FENCE.match(line):
            fenced = not fenced
        elif not fenced and not line.lstrip().startswith(("|", "#")):
            yield WORD.findall(INLINE.sub(lambda m: m.group(1) or " ", line).lower())


def read(directory):
    counts = collections.Counter()
    users = collections.defaultdict(set)
    owners = set()
    total = 0
    for path in sorted(pathlib.Path(directory).rglob("*.md")):
        owner = path.name.split("__")[0]
        owners.add(owner)
        for words in sentences(path):
            total += len(words)
            for form in words + [" ".join(pair) for pair in zip(words, words[1:])]:
                counts[form] += 1
                users[form].add(owner)
    return counts, users, len(owners), total


def main(argv):
    pro, _, _, pro_total = read(argv[0])
    ai, ai_users, ai_owners, ai_total = read(argv[1])
    print(f"words: human {pro_total}, AI {ai_total}; AI owners {ai_owners}")
    rows = []
    for form, n in ai.items():
        share = len(ai_users[form]) / ai_owners
        ai_rate = n / ai_total * 1e5
        pro_rate = pro.get(form, 0) / pro_total * 1e5
        ratio = ai_rate / pro_rate if pro_rate else float("inf")
        if n >= MIN_COUNT and share >= MIN_OWNER_SHARE and ratio >= MIN_RATIO:
            rows.append((n, form, ai_rate, pro.get(form, 0), pro_rate, ratio, share))
    for n, form, ai_rate, p, pro_rate, ratio, share in sorted(rows, reverse=True):
        print(f"{form}\t{n}\t{ai_rate:.0f}\t{p}\t{pro_rate:.1f}\t{ratio:.1f}\t{share:.0%}")


if __name__ == "__main__":
    main(sys.argv[1:])
