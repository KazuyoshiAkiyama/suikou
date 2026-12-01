"""README が、実行できる例をどれだけ早く示すかを計測する。

README は、読者がすぐに試せることが大事だとされる。standard-readme は Install と Usage を
必須の節とし、Usage にコードブロックを求める。この性質を検査できるかを確かめるために、
コーパスごとに次の値を出す。

- コードブロック（``` か ~~~ の囲み）を1つ以上持つ README の割合
- 最初のコードブロックが始まる行の位置（行番号と、全体に対する割合）
- 最初のコードブロックが先頭から 30 行、50 行、100 行以内にある README の割合

使い方:
  python3 research/structure/readme_quickstart.py <名前>=<ディレクトリ>[:<ファイル名に含む語>] ...
"""
import pathlib
import re
import statistics
import sys

FENCE = re.compile(r"^\s{0,3}(```|~~~)")


def first_code_line(src):
    lines = src.splitlines()
    for i, line in enumerate(lines):
        if FENCE.match(line):
            return i + 1, len(lines)
    return None, len(lines)


def main(argv):
    print("| コーパス | 件数 | コードブロックあり | 最初の位置の中央（行） | 中央（割合） | 30 行以内 | 50 行以内 | 100 行以内 | 無いか 100 行より後 |")
    print("|---|---|---|---|---|---|---|---|---|")
    for arg in argv:
        label, _, rest = arg.partition("=")
        directory, _, word = rest.partition(":")
        files = [p for p in sorted(pathlib.Path(directory).rglob("*.md"))
                 if not word or word in p.name.lower()]
        firsts, fractions = [], []
        for p in files:
            line, total = first_code_line(p.read_text(encoding="utf-8", errors="replace"))
            if line is not None:
                firsts.append(line)
                fractions.append(line / max(total, 1))
        n = len(files)
        within = [sum(1 for f in firsts if f <= k) / n for k in (30, 50, 100)]
        print(f"| {label} | {n} | {100 * len(firsts) / n:.1f}% | {statistics.median(firsts):.0f} | "
              f"{statistics.median(fractions):.2f} | " + " | ".join(f"{100 * w:.1f}%" for w in within)
              + f" | {100 * (1 - within[2]):.1f}% |")


if __name__ == "__main__":
    main(sys.argv[1:])
