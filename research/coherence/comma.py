"""読点の使われ方を、直前の語の品詞で分類して比べる。

数ではなく使われ方を見る。同じ密度でも、主題の後ろに置くのと、連用形の
後ろに置くのとでは、文の組み立てが違う。

使い方: python comma.py <corpus/cache のディレクトリ> [...]
"""
import collections, pathlib, re, sys
import fugashi

TAGGER = fugashi.Tagger()
INLINE = re.compile(r"`[^`]*`|\{\{[^}]*\}\}|\[([^\]]*)\]\([^)]*\)|<[^>]+>")
FENCE = re.compile(r"^(```|~~~)")
HEAD = re.compile(r"^#{1,6}\s")
LIST = re.compile(r"^\s*([-*+]|\d+[.)])\s")

# 読点の直前の語を、文の組み立て方で分ける。
def kind(w, prev_surface):
    pos1 = w.feature.pos1
    pos2 = w.feature.pos2 or ""
    form = getattr(w.feature, "cForm", "") or ""
    s = w.surface
    if pos1 == "接続詞":
        return "接続詞"
    if pos1 == "副詞":
        return "副詞"
    if pos1 == "助詞":
        if pos2 == "係助詞":
            return "主題（は・も）"
        if pos2 == "接続助詞":
            if s in ("て", "で"):
                return "テ形"
            if s in ("ば", "と", "たら", "なら", "ては"):
                return "条件"
            if s in ("が", "けれど", "けれども", "のに", "ものの"):
                return "逆接"
            if s in ("ので", "から", "ため"):
                return "理由"
            return "接続助詞その他"
        if pos2 == "格助詞":
            return "格助詞（を・に・で）"
        if pos2 == "副助詞":
            return "副助詞"
        return "助詞その他"
    if pos1 == "動詞" and form.startswith("連用形"):
        return "連用中止"
    if pos1 in ("形容詞", "形状詞") and form.startswith("連用形"):
        return "形容詞の連用"
    if pos1 == "助動詞" and form.startswith("連用形"):
        return "助動詞の連用"
    if pos1 == "名詞":
        return "名詞（並列・同格）"
    return f"その他({pos1})"


def prose(text):
    out, inside = [], False
    for line in text.split("\n"):
        if FENCE.match(line.strip()):
            inside = not inside
            continue
        if inside or not line.strip() or HEAD.match(line) or LIST.match(line) or line.startswith("|"):
            continue
        out.append(INLINE.sub(lambda m: m.group(1) or "", line).strip())
    return "\n".join(out)


def scan(text, counter, stat):
    for sent in re.split(r"(?<=[。？！])", prose(text)):
        sent = sent.strip()
        if len(sent) < 10:
            continue
        words = list(TAGGER(sent))
        n = len(words)
        stat["文"] += 1
        stat["語"] += n
        commas = 0
        for i, w in enumerate(words):
            if w.surface != "、":
                continue
            commas += 1
            stat["読点"] += 1
            # 文の中のどこに置かれたか。前半か後半かを見る。
            stat["位置の和"] += i / max(n - 1, 1)
            if i == 0:
                counter["文頭"] += 1
                continue
            counter[kind(words[i - 1], words[i - 2].surface if i >= 2 else "")] += 1
        if commas:
            stat["読点を持つ文"] += 1
            stat["最大読点"] = max(stat["最大読点"], commas)


def main():
    for d in sys.argv[1:]:
        counter = collections.Counter()
        stat = collections.Counter()
        for p in sorted(pathlib.Path(d).rglob("*.md")):
            try:
                scan(p.read_text(encoding="utf-8", errors="ignore"), counter, stat)
            except Exception:
                continue
        total = sum(counter.values())
        if not total:
            continue
        print("== %s  文 %d / 読点 %d / 読点を持つ文 %.1f%% / 平均位置 %.2f" % (
            pathlib.Path(d).name, stat["文"], stat["読点"],
            100 * stat["読点を持つ文"] / max(stat["文"], 1),
            stat["位置の和"] / max(stat["読点"], 1)))
        for k, v in counter.most_common(12):
            print("   %-18s %5.1f%%" % (k, 100 * v / total))


if __name__ == "__main__":
    main()
