"""AI の文書に偏って現れる用言と副詞を、人間の技術文書と比べて取り出す。

入力は `sentence_tokens` の例が出力する TSV である。名詞は題材に左右されるため、対象にしない。
動詞、形容詞、副詞、接続詞、連体詞、形状詞の語彙素を数える。

出力する条件は、AI の文書での出現数が MIN_COUNT 以上、AI の所有者のうち MIN_OWNER_SHARE 以上が使い、
自立語 10 万語あたりの出現数が人間の文書の MIN_RATIO 倍以上であることである。

使い方:
  cargo run --release --features lindera-unidic --example sentence_tokens -- corpus/cache/pro_ja > pro.tsv
  cargo run --release --features lindera-unidic --example sentence_tokens -- corpus/cache/ai_docs_ja > ai.tsv
  python3 -I research/lexshift/colloquial_ja.py pro.tsv ai.tsv
"""
import collections
import pathlib
import sys

TARGET_POS = {"動詞", "形容詞", "副詞", "接続詞", "連体詞", "形状詞"}
MIN_COUNT = int(sys.argv[3]) if len(sys.argv) > 3 else 30
MIN_OWNER_SHARE = 0.2
MIN_RATIO = 4.0


def read(path):
    counts = collections.Counter()
    users = collections.defaultdict(set)
    owners = set()
    total = 0
    for line in pathlib.Path(path).read_text(encoding="utf-8").split("\n"):
        name, _, tokens = line.partition("\t")
        if not tokens:
            continue
        owner = pathlib.PurePath(name).name.split("__")[0]
        owners.add(owner)
        for token in tokens.split(" "):
            cells = token.split("/")
            if len(cells) < 5:
                continue
            pos, pos2, lemma = cells[1], cells[2], cells[4].split("-")[0]
            if pos in ("助詞", "助動詞", "補助記号", "記号", "空白"):
                continue
            total += 1
            if pos in TARGET_POS and lemma:
                key = (lemma, pos, "補助" if pos2 == "非自立可能" else "")
                counts[key] += 1
                users[key].add(owner)
    return counts, users, len(owners), total


def main(argv):
    pro, _, _, pro_total = read(argv[0])
    ai, ai_users, ai_owners, ai_total = read(argv[1])
    print(f"自立語: 人間 {pro_total}、AI {ai_total}。AI の所有者 {ai_owners}")
    print("語彙素\t品詞\tAI の回数\tAI/10万\t人間の回数\t人間/10万\t倍率\t所有者の割合")
    rows = []
    for key, n in ai.items():
        share = len(ai_users[key]) / ai_owners
        ai_rate = n / ai_total * 1e5
        pro_rate = pro.get(key, 0) / pro_total * 1e5
        ratio = ai_rate / pro_rate if pro_rate else float("inf")
        if n >= MIN_COUNT and share >= MIN_OWNER_SHARE and ratio >= MIN_RATIO:
            rows.append((n, key, ai_rate, pro.get(key, 0), pro_rate, ratio, share))
    for n, key, ai_rate, p, pro_rate, ratio, share in sorted(rows, reverse=True):
        print(f"{key[0]}{'（' + key[2] + '）' if key[2] else ''}\t{key[1]}\t{n}\t{ai_rate:.0f}\t{p}\t{pro_rate:.1f}\t{ratio:.1f}\t{share:.0%}")


if __name__ == "__main__":
    main(sys.argv[1:])
