#!/usr/bin/env python3
"""本文の字数の範囲ごとに、文書指標の発火率を数える。

短い文書で指標の分解能が不足するかを確認する。人間が書いたコーパスを対象にする。
下限を持つ指標は、下限より短い文書では発火しない。下限を設ける前の値は、
下限を追加する前のコミットのバイナリで計測する。

使い方:
  python3 research/shortdoc/metric_by_length.py ja.demonstrative_per_1k corpus/cache/pro_ja
  python3 research/shortdoc/metric_by_length.py ja.keishiki_meishi_per_1k corpus/cache/pro_ja
"""
import json
import pathlib
import re
import subprocess
import sys

FENCE = re.compile(r"```.*?```", re.S)
INLINE = re.compile(r"`[^`]*`|\{\{[^}]*\}\}|\[([^\]]*)\]\([^)]*\)|<[^>]+>")
FRONT = re.compile(r"\A---\n.*?\n---\n", re.S)
BANDS = [(0, 500), (500, 1000), (1000, 2000), (2000, 4000), (4000, 10**9)]


def chars(path):
    text = FRONT.sub("", path.read_text(errors="ignore"))
    text = INLINE.sub(lambda m: m.group(1) or " ", FENCE.sub(" ", text))
    return len(re.sub(r"\s", "", text))


def main(argv):
    metric, dirs = argv[0], [a for a in argv[1:] if not a.startswith("--")]
    files = [p for d in dirs for p in sorted(pathlib.Path(d).rglob("*.md"))]
    fired = {}
    for i in range(0, len(files), 100):
        chunk = [str(p) for p in files[i:i + 100]]
        out = subprocess.run(["./target/release/suikou", "check", *chunk, "--lang", "ja", "--format", "json"],
                             capture_output=True, text=True).stdout
        for name, rep in json.loads(out).items():
            fired[name] = any(d.get("metric") == metric for d in rep["document"])
    print("| 本文の字数 | 文書 | 発火 | 発火率 |")
    print("|---|---|---|---|")
    for lo, hi in BANDS:
        rows = [fired.get(str(p), False) for p in files if lo <= chars(p) < hi]
        if rows:
            label = f"{lo} から {hi - 1}" if hi < 10**9 else f"{lo} 以上"
            print(f"| {label} | {len(rows)} | {sum(rows)} | {100 * sum(rows) / len(rows):.1f}% |")


if __name__ == "__main__":
    main(sys.argv[1:])
