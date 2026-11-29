"""文のつながりと思考の流れを、コーパスごとに測る。

測る対象は3つである。

1. 旧情報の連結。文頭の主題が直前の文に現れるか。Gopen と Swan が
   「topic position に旧情報を置かないと論理の隙間ができる」と述べた形を数える。
2. 関係を示す語。段落の2文目以降が、前の文との関係を示す語で始まるか。
3. 思考の跡。推量、断定、注意の喚起、言い換えなど、書き手の判断が表に出る語の密度。
   Hyland の interactional metadiscourse に当たる区分である。

形態素解析は使わない。表記で近似する。同じ近似をすべてのコーパスへ当てるため、
コーパス間の比較には使える。絶対値は目安である。

使い方: python measure.py <corpus/cache のディレクトリ> [...]
"""
import pathlib, re, sys, statistics as st

INLINE = re.compile(r"`[^`]*`|\{\{[^}]*\}\}|\[([^\]]*)\]\([^)]*\)|<[^>]+>")
FENCE = re.compile(r"^(```|~~~)")
HEAD = re.compile(r"^#{1,6}\s")
LIST = re.compile(r"^\s*([-*+]|\d+[.)])\s")
SENT = re.compile(r"(?<=[。？！])")

# 前の文との関係を示す語。石黒圭の四種十類に対応させ、段落頭に立つ形だけを並べる。
RELATION = (
    "しかし", "だが", "ただし", "一方", "他方", "逆に", "とはいえ", "ところが",
    "そのため", "したがって", "よって", "ゆえに", "この結果", "その結果", "だから",
    "そこで", "そして", "さらに", "また", "加えて", "次に", "まず", "最後に",
    "つまり", "すなわち", "言い換えると", "要するに", "具体的には", "例えば",
    "なお", "ちなみに", "実際", "実際に", "ここで", "このとき", "この際",
    "これにより", "これに対し", "これに対して", "この場合", "その場合",
)

# 書き手の判断が表に出る語。推量、断定、注意、言い換え、評価の5区分。
STANCE = {
    "推量": ("と考えられる", "と思われる", "だろう", "かもしれない", "はずである",
             "はずだ", "とみられる", "推測される", "可能性がある", "おそれがある"),
    "断定": ("必ず", "明らかに", "確実に", "間違いなく", "当然", "もちろん",
             "言うまでもなく", "に他ならない", "にほかならない"),
    "注意": ("注意する", "注意したい", "留意する", "気をつける", "忘れてはならない",
             "見落とし", "ここで重要なのは", "重要なのは", "注目すべき", "見てほしい"),
    "言換": ("つまり", "すなわち", "言い換えると", "要するに", "端的に言えば",
             "別の言い方をすれば"),
    "評価": ("望ましい", "好ましい", "適切である", "不適切", "十分である",
             "不十分", "妥当", "理想的", "現実的ではない"),
}

TOPIC = re.compile(r"^([^、。]{2,14}?)(?:は|が|も|では|には|とは|について|における)")


def prose_paragraphs(text):
    """見出しと箇条書きと符号の領域を除き、段落の列を返す。"""
    out, cur, inside = [], [], False
    for line in text.split("\n"):
        if FENCE.match(line.strip()):
            inside = not inside
            continue
        if inside:
            continue
        if not line.strip() or HEAD.match(line) or LIST.match(line) or line.startswith("|"):
            if cur:
                out.append(" ".join(cur))
                cur = []
            continue
        cur.append(INLINE.sub(lambda m: m.group(1) or "", line).strip())
    if cur:
        out.append(" ".join(cur))
    return [p for p in out if len(p) > 20]


def sentences(par):
    return [s.strip() for s in SENT.split(par) if s.strip()]


def measure(text):
    pars = prose_paragraphs(text)
    body = "".join(pars)
    if len(body) < 200:
        return None
    later, linked, related = 0, 0, 0
    for par in pars:
        ss = sentences(par)
        for i in range(1, len(ss)):
            later += 1
            prev, cur = ss[i - 1], ss[i]
            if any(cur.startswith(w) for w in RELATION):
                related += 1
            m = TOPIC.match(cur)
            if m and len(m.group(1)) >= 2 and m.group(1) in prev:
                linked += 1
    if later < 3:
        return None
    stance = sum(body.count(w) for ws in STANCE.values() for w in ws)
    return {
        "連結数": linked,
        "関係数": related,
        "跡の数": stance,
        "地の文の字数": len(body),
        "2文目以降": later,
    }


def main():
    """合計で出す。文書ごとの母数が小さく、中央値は0に潰れる。"""
    print("%-12s %5s %8s %8s %8s %8s" % ("コーパス", "文書", "2文目+", "連結%", "関係%", "跡/千字"))
    for d in sys.argv[1:]:
        later = linked = related = stance = chars = docs = 0
        for p in sorted(pathlib.Path(d).rglob("*.md")):
            try:
                r = measure(p.read_text(encoding="utf-8", errors="ignore"))
            except Exception:
                continue
            if not r:
                continue
            docs += 1
            later += r["2文目以降"]
            linked += r["連結数"]
            related += r["関係数"]
            stance += r["跡の数"]
            chars += r["地の文の字数"]
        if not docs:
            continue
        print("%-12s %5d %8d %8.1f %8.1f %8.2f" % (
            pathlib.Path(d).name, docs, later,
            100 * linked / max(later, 1), 100 * related / max(later, 1),
            1000 * stance / max(chars, 1)))


if __name__ == "__main__":
    main()
