"""Gemini（neon）が書き直した文書を、書き直す前の同じ文書と対にして、文体の特徴ごとに比べる。

対はコミット 7d07fc5 の親と 7d07fc5 である。内容が同じであるため、題材の違いは差に入らない。
続けて、人間と AI のコーパスを渡すと、文書ごとの四分位範囲を同じ特徴について出力する。

使い方: python3 -I research/neon/measure_pair.py [<コーパスのディレクトリ> ...]
"""
import collections
import math
import pathlib
import re
import statistics as st
import subprocess
import sys

import fugashi

TAGGER = fugashi.Tagger()
COMMIT = "7d07fc5"
FENCE = re.compile(r"^\s*(```|~~~)")
SKIP = re.compile(r"^\s*(#{1,6}\s|[-*+]\s|\d+[.)]\s|\||>|---|<|:::)")
INLINE = re.compile(r"\{\{[^}]*\}\}|<[^>]+>")
LINK = re.compile(r"!?\[([^\]]*)\]\([^)]*\)")
CODE = re.compile(r"`[^`]*`")
SENT = re.compile(r"(?<=[。？！])")
RELATION = re.compile(
    r"^(しかし|だが|ただし|一方|逆に|そのため|したがって|よって|この結果|その結果|そこで|そして|さらに|"
    r"また|加えて|次に|まず|最後に|つまり|すなわち|具体的には|例えば|たとえば|なお|実際|これにより|この場合|その場合)")
POINTER = re.compile(r"^(この|その|これ|それ|こう|そう|前者|後者|同)")
COMPOUND = re.compile(r"において|における|に基づ|に対し|に対す|によって|により|による|として|に関し|に関す|に応じ|に伴")
REASON = re.compile(r"(?<!その)(?<!この)ため、")
SIMILE = re.compile(r"のような|のように|みたいな|まるで|ごとく")
NEGATIVE = re.compile(r"(ない|ません|なかった|ぬ)。?$")
POLITE = re.compile(r"(です|ます|ません|ました|でした|ください|でしょう|ましょう)。?$")


def paragraphs(text):
    """見出し、箇条書き、表、コードを除き、折り返しをつないだ段落の列を返す。"""
    if text.startswith("---\n"):
        text = text.split("\n---\n", 1)[-1]
    out, cur, inside = [], [], False
    for line in text.split("\n"):
        if FENCE.match(line):
            inside = not inside
            line = ""
        if inside or not line.strip() or SKIP.match(line):
            if cur:
                out.append("".join(cur))
                cur = []
            continue
        cur.append(LINK.sub(r"\1", CODE.sub("Ａ", INLINE.sub("", line))).replace("**", "").strip())
    if cur:
        out.append("".join(cur))
    return out


def features(text):
    paras = [[s.strip() for s in SENT.split(p) if len(s.strip()) >= 5] for p in paragraphs(text)]
    paras = [p for p in paras if p]
    sents = [s for p in paras for s in p]
    kana = sum(len(re.findall(r"[ぁ-ん]", s)) for s in sents)
    if len(sents) < 20 or kana < 300:
        return None
    chars = sum(map(len, sents))
    lens = [len(s) for s in sents]
    later = [s for p in paras for s in p[1:]]
    c = collections.Counter()
    ends = []
    for s in sents:
        ws = list(TAGGER(s))
        c["語"] += len(ws)
        for i, w in enumerate(ws):
            f = w.feature
            nxt = ws[i + 1].feature if i + 1 < len(ws) else None
            form = f.cForm or ""
            if f.goshu in ("漢", "和", "外") and f.pos1 in ("名詞", "動詞", "形容詞", "形状詞", "副詞"):
                if not (f.pos2 == "数詞" or f.pos2 == "非自立可能" and f.pos1 == "動詞"):
                    c["語種"] += 1
                    c[f.goshu] += 1
            if f.pos1 == "動詞" and f.pos2 == "一般":
                c["和語の動詞"] += f.goshu == "和"
            if f.pos3 == "サ変可能" and nxt and nxt.lemma == "為る":
                c["サ変"] += 1
            if f.pos1 == "助動詞" and f.lemma in ("れる", "られる"):
                c["受身"] += 1
            if f.pos1 in ("動詞", "助動詞", "形容詞") and form.startswith("連体形") and nxt and nxt.pos1 == "名詞":
                c["連体修飾"] += 1
            if f.pos1 in ("動詞", "助動詞") and form.startswith("連用形") and i + 1 < len(ws) and ws[i + 1].surface == "、":
                c["連用中止"] += 1
            if f.pos2 == "接続助詞" and f.lemma != "て" or w.surface in ("ため", "場合", "際"):
                c["従属節"] += 1
            if f.pos1 == "助詞" and f.pos2 == "係助詞" and w.surface == "は":
                c["主題"] += 1
        ends.append("".join(w.surface for w in ws if w.surface != "。")[-2:])
    neg = [bool(NEGATIVE.search(s)) for s in sents]
    pairs = [(bool(NEGATIVE.search(a)), bool(NEGATIVE.search(b))) for p in paras for a, b in zip(p, p[1:])]
    per_k = lambda n: 1000 * n / chars
    per_w = lambda n: 100 * n / c["語"]
    out = {
        "文長の中央（字）": st.median(lens),
        "20字以下の文%": 100 * sum(n <= 20 for n in lens) / len(lens),
        "80字以上の文%": 100 * sum(n >= 80 for n in lens) / len(lens),
        "文長の変動係数": st.pstdev(lens) / st.mean(lens),
        "読点/文": sum(s.count("、") for s in sents) / len(sents),
        "文/段落": len(sents) / len(paras),
        "漢字%": 100 * sum(len(re.findall(r"[一-龥]", s)) for s in sents) / chars,
        "ひらがな%": 100 * kana / chars,
        "カタカナ%": 100 * sum(len(re.findall(r"[ァ-ヶー]", s)) for s in sents) / chars,
        "漢語%": 100 * c["漢"] / max(c["語種"], 1),
        "和語%": 100 * c["和"] / max(c["語種"], 1),
        "外来語%": 100 * c["外"] / max(c["語種"], 1),
        "和語の動詞/(和語の動詞+サ変)%": 100 * c["和語の動詞"] / max(c["和語の動詞"] + c["サ変"], 1),
        "複合助詞/千字": per_k(sum(len(COMPOUND.findall(s)) for s in sents)),
        "連体修飾/百語": per_w(c["連体修飾"]),
        "従属節/百語": per_w(c["従属節"]),
        "連用中止/百語": per_w(c["連用中止"]),
        "主題/百語": per_w(c["主題"]),
        "受身/百語": per_w(c["受身"]),
        "「ため、」の節/百文": 100 * sum(bool(REASON.search(s)) for s in sents) / len(sents),
        "「ためである」の文/百文": 100 * sum(bool(re.search(r"ため(である|です|だ)。?$", s)) for s in sents) / len(sents),
        "否定で終わる文%": 100 * sum(neg) / len(neg),
        "否定から肯定へ進む隣接%": 100 * sum(a and not b for a, b in pairs) / max(len(pairs), 1),
        "肯定から否定へ進む隣接%": 100 * sum(b and not a for a, b in pairs) / max(len(pairs), 1),
        "関係を示す単語で始まる2文目以降%": 100 * sum(bool(RELATION.match(s)) for s in later) / max(len(later), 1),
        "前を指す単語で始まる2文目以降%": 100 * sum(bool(POINTER.match(s)) for s in later) / max(len(later), 1),
        "「という」/千字": per_k(sum(s.count("という") for s in sents)),
        "直喩/千字": per_k(sum(len(SIMILE.findall(s)) for s in sents)),
        "最多の文末の割合%": 100 * collections.Counter(ends).most_common(1)[0][1] / len(ends),
        "敬体の文%": 100 * sum(bool(POLITE.search(s)) for s in sents) / len(sents),
    }
    return out


def sign_p(up, down):
    n, k = up + down, min(up, down)
    return min(1.0, 2 * sum(math.comb(n, i) for i in range(k + 1)) / 2 ** n) if n else 1.0


def show(rev, path):
    r = subprocess.run(["git", "show", f"{rev}:{path}"], capture_output=True, text=True)
    return r.stdout if r.returncode == 0 else ""


def pair_table(rows):
    print("| 特徴 | 書き直し前 | neon | 上昇 | 下降 | 確率 |\n|---|---|---|---|---|---|")
    for k in rows[0][0]:
        up = sum(b[k] > a[k] for a, b in rows)
        down = sum(b[k] < a[k] for a, b in rows)
        print("| %s | %.2f | %.2f | %d | %d | %.4f |" % (
            k, st.median(a[k] for a, _ in rows), st.median(b[k] for _, b in rows), up, down, sign_p(up, down)))


def main():
    names = subprocess.run(["git", "show", "--name-only", "--format=", COMMIT],
                           capture_output=True, text=True, check=True).stdout.split()
    rows, used = [], []
    for name in names:
        a, b = features(show(COMMIT + "^", name)), features(show(COMMIT, name))
        if a and b:
            rows.append((a, b))
            used.append(name)
    print("対 %d 件: %s\n" % (len(rows), "、".join(used)))
    pair_table(rows)
    for d in sys.argv[1:]:
        docs = [r for p in sorted(pathlib.Path(d).rglob("*.md"))
                if (r := features(p.read_text(encoding="utf-8", errors="ignore")))]
        if len(docs) < 4:
            print(f"\n{d}: 計測できる文書が {len(docs)} 件しかない")
            continue
        print(f"\n{pathlib.Path(d).name}  文書 {len(docs)} 件\n\n| 特徴 | 第1四分位 | 中央 | 第3四分位 |\n|---|---|---|---|")
        for k in docs[0]:
            q = st.quantiles([r[k] for r in docs], n=4)
            print("| %s | %.2f | %.2f | %.2f |" % (k, *q))


if __name__ == "__main__":
    main()
