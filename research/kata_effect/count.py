import sys, re, os, pathlib
# 対になる5組。漢語とカタカナ語の両側を数える。
PAIRS = [("一覧","リスト"),("記録","ログ"),("版","バージョン"),("経路","パス"),("分岐","ブランチ")]
FENCE = re.compile(r"```.*?```", re.S)
INLINE = re.compile(r"`[^`]*`")
def body(p):
    t = pathlib.Path(p).read_text(encoding="utf-8")
    return INLINE.sub("", FENCE.sub("", t))
def tally(d):
    out = {}
    for f in sorted(os.listdir(d)):
        if not f.endswith(".md"): continue
        t = body(os.path.join(d, f))
        out[f] = ({k: t.count(k) for k, _ in PAIRS}, {v: t.count(v) for _, v in PAIRS}, len(t))
    return out
a, b = tally(sys.argv[1]), tally(sys.argv[2])
print("対になる文書\t" + "\t".join(f"{k}/{v}" for k, v in PAIRS) + "\t字数")
for f in sorted(set(a) | set(b)):
    for name, t in (("A", a.get(f)), ("B", b.get(f))):
        if t is None:
            print(f"{f}\t{name}\t欠落"); continue
        kg, kt, n = t
        cells = "\t".join(f"{kg[k]}/{kt[v]}" for k, v in PAIRS)
        print(f"{f}\t{name}\t{cells}\t{n}")
print()
print("合計\t" + "\t".join(f"{k}/{v}" for k, v in PAIRS))
for name, t in (("A", a), ("B", b)):
    kg = {k: sum(v[0][k] for v in t.values()) for k, _ in PAIRS}
    kt = {v: sum(x[1][v] for x in t.values()) for _, v in PAIRS}
    print(f"{name}\t" + "\t".join(f"{kg[k]}/{kt[v]}" for k, v in PAIRS))
print()
print("対ごとの向き（漢語の件数 A→B）")
for k, v in PAIRS:
    down = up = same = 0
    for f in sorted(set(a) & set(b)):
        x, y = a[f][0][k], b[f][0][k]
        if y < x: down += 1
        elif y > x: up += 1
        else: same += 1
    print(f"{k}→{v}\t減 {down}\t増 {up}\t変化なし {same}")
