"""同梱の対応表を、参照コーパス全体と許可語の両方から監査する。

使い方: python audit_pairs.py <コーパスのディレクトリ> <対応表 toml> [<許可語 toml> ...]

採否の基準は `kata_pairs.py` から取る。写し取らない。
基準を満たさない組は対応表から外す候補である。

許可語を渡すと、利用者が無効にした語と基準の判定を突き合わせる。
基準を満たさない組を利用者側の設定が覆っている状態を見つけられる。
`分岐` と `走査` はこの経路で見つかった。経緯は D-55 にある。
"""
import collections
import pathlib
import sys
import tomllib

from kata_pairs import (
    INLINE,
    MAX_KANGO_PER_100K,
    MIN_SHARE,
    MIN_TOTAL,
    TAGGER,
    norm,
)
from chunks import aligned, kind


def counts(paths):
    """分野ごとに自立語の出現数を数える。コードの塊は除く。"""
    c = collections.Counter()
    for p in paths:
        for ch in aligned(pathlib.Path(p).read_text(errors="ignore")):
            if kind(ch) == "code":
                continue
            for w in TAGGER(INLINE.sub(lambda m: m.group(1) or " ", ch)):
                f = w.feature
                if f.pos1 in ("名詞", "動詞", "形容詞", "形状詞", "副詞"):
                    c[norm(f.lemma or w.surface)] += 1
    return c


def verdict(a, b, max_kango):
    """基準を外れた理由を並べる。満たす場合は空の列を返す。"""
    out = []
    if a + b < MIN_TOTAL:
        out.append("標本不足")
    if a > max_kango:
        out.append("上限超")
    if a and b / a < MIN_SHARE:
        out.append("優勢でない")
    if not a and not b:
        out.append("出現なし")
    return out


def main():
    corpus = pathlib.Path(sys.argv[1])
    pairs = tomllib.loads(pathlib.Path(sys.argv[2]).read_text(encoding="utf-8"))["pairs"]
    allowed = set()
    for p in sys.argv[3:]:
        raw = tomllib.loads(pathlib.Path(p).read_text(encoding="utf-8"))
        allowed.update(raw.get("words", []))

    groups = collections.defaultdict(list)
    for p in sorted(corpus.glob("*.md")):
        groups[p.name.split("__")[0]].append(p)
    per = {g: counts(ps) for g, ps in groups.items()}
    total = collections.Counter()
    for c in per.values():
        total.update(c)
    max_kango = MAX_KANGO_PER_100K * sum(total.values()) / 100_000
    print(f"自立語 {sum(total.values())} 語、分野 {sorted(groups)}、上限 {max_kango:.1f} 件")

    rows = []
    for kan, kata in sorted(pairs.items()):
        a, b = total[kan], total[kata]
        rows.append((kan, kata, a, b, verdict(a, b, max_kango)))

    bad = [r for r in rows if r[4]]
    print(f"\n基準を満たさない組: {len(bad)} / {len(rows)}")
    if bad:
        print("組\t漢語\tカタカナ\t理由\t分野ごとの漢語")
    for kan, kata, a, b, why in sorted(bad, key=lambda r: -r[2]):
        detail = " ".join(f"{g}={per[g][kan]}" for g in sorted(groups) if per[g][kan])
        print(f"{kan}→{kata}\t{a}\t{b}\t{'、'.join(why)}\t{detail}")

    if not allowed:
        return
    cancelled = [r for r in rows if r[0] in allowed]
    print(f"\n許可語で無効にしている組: {len(cancelled)}")
    print("組\t漢語\tカタカナ\t判定")
    for kan, kata, a, b, why in sorted(cancelled, key=lambda r: -r[2]):
        print(f"{kan}→{kata}\t{a}\t{b}\t{'、'.join(why) or '基準を満たす'}")
    overlap = [r for r in cancelled if r[4]]
    if overlap:
        print("\n基準を満たさない組を許可語が覆っている。対応表から外す候補である。")
        for kan, kata, _, _, _ in overlap:
            print(f"  {kan}→{kata}")


if __name__ == "__main__":
    main()
