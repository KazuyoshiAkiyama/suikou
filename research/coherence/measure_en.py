"""英語の文のつながりを、コーパスごとに測る。

日本語で測った性質（measure.py、topic.py、redundancy.py）が英語にも現れるかを確かめる。
測る対象は次のとおりである。

1. 関係を示す単語。段落の2文目以降が、前の文との関係を示す単語で始まる比率と、その内訳。
2. 例示と言い換え。位置を問わず、千単語あたりの密度と、1件も無い文書の比率。
3. 文の長さと従属節。1文の単語数と、百単語あたりの従属接続詞。
4. 前を指す文頭。段落の2文目以降が This、These、It などで始まる比率。
5. 冗長な形。plainlanguage.gov が挙げる隠れた動詞と、支えの句の千単語あたりの密度。

品詞解析は使わず、表記で近似する。同じ近似をすべてのコーパスへ当てるため、
コーパス間の比較には使える。絶対値は目安である。

使い方: python measure_en.py <corpus/cache のディレクトリ> [...]
"""
import pathlib
import re
import statistics as st
import sys

INLINE = re.compile(r"`[^`]*`|\{\{[^}]*\}\}|<[^>]+>")
LINK = re.compile(r"\[([^\]]*)\]\([^)]*\)")
FENCE = re.compile(r"^\s*(```|~~~)")
SKIP = re.compile(r"^\s*(#{1,6}\s|[-*+]\s|\d+[.)]\s|\||>|---|title:|doctype:)")
SENT = re.compile(r"(?<=[.?!])\s+(?=[A-Z])")
WORD = re.compile(r"[A-Za-z][A-Za-z'-]*")

RELATION = {
    "逆接・対比": ("however", "but", "yet", "instead", "conversely", "in contrast",
                   "on the other hand", "by contrast", "still", "nevertheless",
                   "otherwise", "that said"),
    "帰結・理由": ("therefore", "thus", "so", "as a result", "consequently", "hence",
                   "because of this", "for this reason", "this means", "accordingly"),
    "追加": ("also", "in addition", "additionally", "furthermore", "moreover", "and"),
    "順序": ("first", "second", "then", "next", "finally", "after that", "once"),
    "例示": ("for example", "for instance", "as an example", "consider", "take"),
    "換言": ("in other words", "that is", "put another way", "to put it", "in short",
             "specifically", "in particular"),
    "条件": ("if", "when", "in that case", "in this case", "unless"),
}
EXAMPLE = re.compile(r"\b(for example|for instance|e\.g\.|as an example|such as)\b", re.I)
RESTATE = re.compile(r"\b(in other words|that is,|i\.e\.|put another way|to put it|which means)\b", re.I)
SUBORD = re.compile(r"\b(because|since|so that|although|though|while|whereas|unless|if|when|until|once)\b", re.I)
BACK = re.compile(r"^(this|these|that|those|it|they|such|both|each|the same)\b", re.I)
STOP = re.compile(r"\b(the|of|and|to|a|in|is|that|for|it|with|as|on|be|this|are|by|or)\b", re.I)
WORDY = {
    "隠れた動詞": re.compile(r"\b(perform|conduct|carry out|make|provide|give)s?\s+(an?|the)\s+\w+(tion|ment|sis|ance|ence|al)\b", re.I),
    "in order to": re.compile(r"\bin order to\b", re.I),
    "支えの句": re.compile(r"\b(with regard to|with respect to|in terms of|in the case of|in the context of|due to the fact that|the fact that|it is important to note|it should be noted)\b", re.I),
    "there is/are": re.compile(r"\bthere (is|are|was|were)\b", re.I),
}


def paragraphs(text):
    out, cur, fence = [], [], False
    for line in text.splitlines():
        if FENCE.match(line):
            fence = not fence
            continue
        if fence:
            continue
        if not line.strip() or SKIP.match(line):
            if cur:
                out.append(" ".join(cur))
                cur = []
            continue
        cur.append(LINK.sub(r"\1", INLINE.sub(" ", line)).strip())
    if cur:
        out.append(" ".join(cur))
    return [p for p in out if len(WORD.findall(p)) >= 8]


def relation_of(sentence):
    low = sentence.lower().lstrip("*_ ")
    for kind, words in RELATION.items():
        for w in words:
            if low.startswith(w) and not low[len(w):len(w) + 1].isalpha():
                return kind
    return None


def measure(path):
    paras = paragraphs(path.read_text(encoding="utf-8", errors="ignore"))
    body = " ".join(paras)
    words = len(WORD.findall(body))
    if words < 300:
        return None
    # 英語以外の文書を除く。機能語が単語の2割に満たない文書は英語とみなさない。
    if len(STOP.findall(body)) / words < 0.2:
        return None
    lens, later, rel, back, back_only = [], 0, {}, 0, 0
    for p in paras:
        ss = [s for s in SENT.split(p) if len(WORD.findall(s)) >= 4]
        lens += [len(WORD.findall(s)) for s in ss]
        for s in ss[1:]:
            later += 1
            k = relation_of(s)
            if k:
                rel[k] = rel.get(k, 0) + 1
            if BACK.match(s.lstrip("*_ ")):
                back += 1
                if not k:
                    back_only += 1
    if later < 10 or not lens:
        return None
    row = {
        "later": later,
        "link": (sum(rel.values()) + back_only) / later,
        "words": words,
        "sent_len": st.median(lens),
        "short": sum(1 for n in lens if n <= 8) / len(lens),
        "rel": sum(rel.values()) / later,
        "back": back / later,
        "example": len(EXAMPLE.findall(body)) / words * 1000,
        "restate": len(RESTATE.findall(body)) / words * 1000,
        "subord": len(SUBORD.findall(body)) / words * 100,
        "rel_kinds": rel,
    }
    for name, rx in WORDY.items():
        row[name] = len(rx.findall(body)) / words * 1000
    return row


def main(dirs):
    for d in dirs:
        rows = [r for f in sorted(pathlib.Path(d).rglob("*.md")) if (r := measure(f))]
        if not rows:
            continue
        med = lambda k: st.median(r[k] for r in rows)
        kinds = {}
        for r in rows:
            for k, v in r["rel_kinds"].items():
                kinds[k] = kinds.get(k, 0) + v
        total = sum(kinds.values()) or 1
        print(f"\n== {d}  文書 {len(rows)}")
        print(f"1文の単語数（中央） {med('sent_len'):.1f}   8単語以下の文 {med('short') * 100:.1f}%")
        print(f"従属接続詞/100単語 {med('subord'):.2f}")
        print(f"関係を示す単語で始まる文 {med('rel') * 100:.1f}%   前を指す文頭 {med('back') * 100:.1f}%")
        print("内訳 " + "  ".join(f"{k} {v / total * 100:.1f}%" for k, v in sorted(kinds.items(), key=lambda x: -x[1])))
        print(f"例示/千単語 中央 {med('example'):.2f}  平均 {st.mean(r['example'] for r in rows):.2f}  0件の文書 {sum(1 for r in rows if r['example'] == 0) / len(rows) * 100:.1f}%")
        print(f"換言/千単語 平均 {st.mean(r['restate'] for r in rows):.2f}  0件の文書 {sum(1 for r in rows if r['restate'] == 0) / len(rows) * 100:.1f}%")
        long = [r for r in rows if r["later"] >= 20]
        if long:
            print(f"つながりを示す文頭（関係か前を指す）: 中央 {st.median(r['link'] for r in long) * 100:.1f}%  "
                  + "  ".join(f"<{t:.2f}: {sum(1 for r in long if r['link'] < t) / len(long) * 100:.1f}%" for t in (0.06, 0.08, 0.10))
                  + f"  （2文目以降が20文以上の文書 {len(long)}）")
        print("冗長な形/千単語（平均） " + "  ".join(f"{n} {st.mean(r[n] for r in rows):.2f}" for n in WORDY))


if __name__ == "__main__":
    main(sys.argv[1:])
