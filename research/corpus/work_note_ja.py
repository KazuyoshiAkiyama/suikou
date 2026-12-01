"""備忘の形が現れる文書の割合を、日本語の AI の文書と人間の文書で比べる。

`structure/work-note` が検出する形と、規則にしていない候補の両方を数える。
正規表現は measure_ai_authored.py と同じものを使う。コードブロックとインラインコードは除く。

使い方: python3 research/corpus/work_note_ja.py
"""
import pathlib
import re
import sys

sys.path.insert(0, str(pathlib.Path(__file__).parent))
from measure_ai_authored import EXTRA_JA, WORK_JA  # noqa: E402

FENCE = re.compile(r"```.*?```", re.S)
INLINE = re.compile(r"`[^`]*`")
CORPORA = [
    ("AI（ai_docs_ja）", "corpus/cache/ai_docs_ja"),
    ("人間の解説（pro_ja）", "corpus/cache/pro_ja"),
    ("人間の手順書（howto_ja）", "corpus/cache/howto_ja"),
    ("README（readmes_ja）", "corpus/cache/readmes_ja"),
]


def main():
    forms = {**WORK_JA, **EXTRA_JA}
    print("| 形 | " + " | ".join(name for name, _ in CORPORA) + " |")
    print("|---|" + "---|" * len(CORPORA))
    texts = []
    for _, d in CORPORA:
        files = sorted(pathlib.Path(d).rglob("*.md"))
        texts.append([INLINE.sub(" ", FENCE.sub(" ", p.read_text(errors="ignore"))) for p in files])
    for label, pat in forms.items():
        rx = re.compile(pat)
        cells = []
        for docs in texts:
            hit = sum(1 for t in docs if rx.search(t))
            cells.append(f"{100 * hit / len(docs):.1f}%（{hit}/{len(docs)}）")
        print(f"| {label} | " + " | ".join(cells) + " |")
    rx = re.compile("|".join(WORK_JA.values()))
    cells = []
    for docs in texts:
        hit = sum(1 for t in docs if rx.search(t))
        cells.append(f"{100 * hit / len(docs):.1f}%（{hit}/{len(docs)}）")
    print("| 規則の4つの形のいずれか | " + " | ".join(cells) + " |")


if __name__ == "__main__":
    main()
