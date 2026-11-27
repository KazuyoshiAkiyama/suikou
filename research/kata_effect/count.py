"""条件ごとに対の両側の出現数と、分量と箇条書きの割合を数える。

使い方:

    python3 count.py <条件のディレクトリ> [<条件のディレクトリ> ...]

ディレクトリ名をそのまま条件の名前に使う。コードブロックとインラインコードを除く。
`パス` は `パスワード` の一部としても現れるため、正味の件数を別に出す。
"""

import os
import pathlib
import re
import sys

PAIRS = [
    ("一覧", "リスト"),
    ("記録", "ログ"),
    ("版", "バージョン"),
    ("経路", "パス"),
    ("分岐", "ブランチ"),
]
# 仕様が与えた語と、指示に無いのに置き換わった先。対応表の外への広がりを見る。
OUTSIDE = [
    ("証票", "トークン"),
    ("指紋", "ハッシュ"),
    ("切り戻し", "ロールバック"),
    ("保持", "キャッシュ"),
]
# カタカナ語が別の語の一部として現れる組。差し引く。
INSIDE = {"パス": ["パスワード"]}
FENCE = re.compile(r"```.*?```", re.S)
INLINE = re.compile(r"`[^`]*`")
ITEM = ("-", "*", "1.", "2.", "3.", "4.", "5.")


def body(path):
    text = pathlib.Path(path).read_text(encoding="utf-8")
    return INLINE.sub("", FENCE.sub("", text))


def katakana_count(text, word):
    n = text.count(word)
    for longer in INSIDE.get(word, []):
        n -= text.count(longer)
    return n


def measure(directory):
    out = {}
    for name in sorted(os.listdir(directory)):
        if not name.endswith(".md"):
            continue
        text = body(os.path.join(directory, name))
        lines = [l for l in text.splitlines() if l.strip()]
        prose = [l for l in lines if not l.startswith("#")]
        items = [l for l in prose if l.lstrip().startswith(ITEM)]
        out[name] = {
            "kango": {k: text.count(k) for k, _ in PAIRS},
            "kata": {v: katakana_count(text, v) for _, v in PAIRS},
            "spec": {k: text.count(k) for k, _ in OUTSIDE},
            "spec_kata": {v: text.count(v) for _, v in OUTSIDE},
            "chars": len("".join(text.split())),
            "item_share": len(items) / max(1, len(prose)),
        }
    return out


def main(dirs):
    conditions = [(pathlib.Path(d).name, measure(d)) for d in dirs]
    header = "\t".join(f"{k}/{v}" for k, v in PAIRS)
    print(f"条件\t{header}\t漢語の計\tカタカナ語の計\t平均字数\t箇条書きの割合")
    for name, docs in conditions:
        kango = {k: sum(d["kango"][k] for d in docs.values()) for k, _ in PAIRS}
        kata = {v: sum(d["kata"][v] for d in docs.values()) for _, v in PAIRS}
        cells = "\t".join(f"{kango[k]}/{kata[v]}" for k, v in PAIRS)
        chars = sum(d["chars"] for d in docs.values()) / max(1, len(docs))
        share = sum(d["item_share"] for d in docs.values()) / max(1, len(docs))
        print(
            f"{name}\t{cells}\t{sum(kango.values())}\t{sum(kata.values())}"
            f"\t{chars:.0f}\t{share:.2f}"
        )
    print("\n対応表の外（仕様が与えた語/置き換わった先）")
    header = "\t".join(f"{k}/{v}" for k, v in OUTSIDE)
    print(f"条件\t{header}")
    for name, docs in conditions:
        given = {k: sum(d["spec"][k] for d in docs.values()) for k, _ in OUTSIDE}
        moved = {v: sum(d["spec_kata"][v] for d in docs.values()) for _, v in OUTSIDE}
        cells = "\t".join(f"{given[k]}/{moved[v]}" for k, v in OUTSIDE)
        print(f"{name}\t{cells}")
    if len(conditions) < 2:
        return
    base_name, base = conditions[0]
    print(f"\n対ごとの向き（漢語の件数、{base_name} との対で数える）")
    for name, docs in conditions[1:]:
        shared = sorted(set(base) & set(docs))
        for k, v in PAIRS:
            down = sum(1 for f in shared if docs[f]["kango"][k] < base[f]["kango"][k])
            up = sum(1 for f in shared if docs[f]["kango"][k] > base[f]["kango"][k])
            same = len(shared) - down - up
            print(f"{name}\t{k}→{v}\t減 {down}\t増 {up}\t変化なし {same}")


if __name__ == "__main__":
    if len(sys.argv) < 2:
        print(__doc__)
        sys.exit(2)
    main(sys.argv[1:])
