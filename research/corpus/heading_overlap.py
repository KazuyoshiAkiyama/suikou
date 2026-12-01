"""節の見出しの単語が、その節の本文に現れない割合を数える。

節の本文が見出しに答えているかを、単語の重なりで判定できるかを確認する。
見出しから漢字かカタカナの2字以上の連続を取り出し、どれも本文に現れない節を数える。
見出しに該当する単語が無い節と、本文が 50 字に満たない節は数えない。

使い方: python3 research/corpus/heading_overlap.py corpus/cache/native_ja corpus/cache/ai_docs_ja
"""
import pathlib
import re
import statistics
import sys

FENCE = re.compile(r"```.*?```", re.S)
WORD = re.compile(r"[一-鿿]{2,}|[ァ-ー]{2,}")


def rates(d):
    out = []
    for p in sorted(pathlib.Path(d).rglob("*.md")):
        text = FENCE.sub("", p.read_text(errors="ignore"))
        parts = re.split(r"^(#{2,6}\s.*)$", text, flags=re.M)
        total = miss = 0
        for head, body in zip(parts[1::2], parts[2::2]):
            words = set(WORD.findall(head))
            if not words or len(re.sub(r"\s", "", body)) < 50:
                continue
            total += 1
            miss += not any(w in body for w in words)
        if total >= 3:
            out.append(miss / total)
    return out


for d in sys.argv[1:]:
    r = rates(d)
    q = statistics.quantiles(r, n=4)
    print(f"{d}: {len(r)} 文書、見出しの単語が本文に現れない節の割合 第1四分位 {q[0]:.2f} 中央 {q[1]:.2f} 第3四分位 {q[2]:.2f}")
