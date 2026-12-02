"""ドキュメントタイプごとに、人間の文書でよく使われる英語の文の型を取り出す。

文の型は、具体的な語句を `…` に置き換えて、文の骨組みだけを残したものである。
`If you use a proxy, set the variable first.` は `If you …, do ….` になり、
`This option is ignored when the file exists.` は `This … is … when ….` になる。
日本語の `frames_ja.py` に対応する。一から文を書くときと、書いた文を手直しするときに、
書き方の例として使う。

英語では形態素解析を使わない。骨組みを作る語は閉じた集合であり、語の一覧で取り出せるためである。
取り出し方は次のとおりである。

1. `extract_en.py` と同じ前処理で、地の文と箇条書きの項目を文に分ける。MAX_WORDS 語を超える文は
   対象にしない。
2. 文をコンマで節に分ける。節が MAX_CLAUSES を超える文は対象にしない。
3. 節ごとに、骨組みを作る語（STRUCTURE と UNITS）を残して、それ以外の語の連なりを `…` に置き換える。
   骨組みを作る語は、接続の語、指示の語と代名詞、be 動詞、助動詞、否定である。
   前置詞と冠詞と and / or は残さない。`to` は節の先頭にあるときだけ残す（目的を表す `To …,`）。
4. 節の先頭の語が命令の動詞（IMPERATIVE）なら、`do` で代表させる。働きの違う動詞
   （`see`、`note`、`make sure` など）は、そのまま残す。
5. 文の全体の型（sentence）に加えて、文末でない節（link）と最後の節（end）を別々に数える。

数え方と出力の形は `frames_ja.py` と同じである。所有者は、ファイル名を `__` で区切った先頭の欄から取る。
ディレクトリの後ろに `@1` を付けると2番目の欄から、`@file` を付けるとファイルごとに別の所有者として数える。

使い方:
  python3 -I research/phrases/frames_en.py <出力する TOML> <タイプ>=<ディレクトリ>[,<ディレクトリ>...] ...
"""

import collections
import os
import pathlib
import re
import sys

sys.path.insert(0, str(pathlib.Path(__file__).parent))
from extract_en import owner_of, sentences  # noqa: E402

MAX_WORDS = 30
MAX_CLAUSES = 3
MAX_KEPT = 6
SHARE_MIN = 0.08
OWNERS_MIN = 5
UNITS = ["for example", "for instance", "in order to", "so that", "such as", "instead of", "rather than",
         "as well as", "make sure", "by default", "in this case", "in addition", "in other words",
         "that is", "as a result", "note that", "need to", "needs to", "have to", "has to", "want to",
         "wants to", "be able to", "even if", "even though", "as long as", "in contrast", "on the other hand",
         "at this point", "for now", "of course", "in particular", "in general", "in practice",
         "in fact", "let's", "there is", "there are", "you can", "we can"]
STRUCTURE = set("""if when once while because since although though unless until whether that which who
but so however therefore thus instead otherwise also then now first next finally
this these it we you i there here they
is are was were be been am isn't aren't
can could should must may might will would cannot can't won't shouldn't
do does did don't doesn't didn't not no never
please""".split())
IMPERATIVE = set("""run install use add create set open click select copy download start update replace remove
configure build clone edit enter type choose go navigate save restart follow keep specify include call pass
define import change enable disable delete put write visit find look wait repeat apply deploy test""".split())
VERBATIM = set("see refer note remember ensure verify check consider try avoid".split())
WORD = re.compile(r"[A-Za-z][A-Za-z']*|X|N")


def clause_frame(text, first):
    low = text.lower()
    for unit in UNITS:
        low = re.sub(rf"\b{unit}\b", unit.replace(" ", "_"), low)
    words = WORD.findall(low.replace("_", " ").replace(" ", "_")) if False else re.findall(r"[a-z_][a-z_']*|x|n", low)
    if not words:
        return None, 0
    out = []
    kept = 0
    for i, w in enumerate(words):
        plain = w.replace("_", " ")
        keep = "_" in w or w in STRUCTURE
        if i == 0 and w == "to":
            keep = True
        if i == 0 and w == "by":
            keep = True
        if i == 0 and w in VERBATIM:
            keep = True
        if i == 0 and w in IMPERATIVE:
            keep, plain = True, "do"
        if i == 1 and words[0] == "please" and w in IMPERATIVE | VERBATIM:
            keep, plain = True, "do" if w in IMPERATIVE else w
        if keep:
            out.append(plain)
            kept += 1
        elif not out or out[-1] != "…":
            out.append("…")
    return " ".join(out), kept


def frame_of(sentence):
    body = sentence.rstrip(".!?:")
    if len(WORD.findall(body)) > MAX_WORDS or re.search(r"[();\"]", body):
        return None
    clauses = [c.strip() for c in body.split(",")]
    if len(clauses) > MAX_CLAUSES or not all(clauses):
        return None
    parts = []
    total = 0
    for n, clause in enumerate(clauses):
        part, kept = clause_frame(clause, n == 0)
        if part is None:
            return None
        total += kept
        # 「A, B, and C」のような並列は1つの `…` にまとめる。
        if part == "…" and parts and n < len(clauses) - 1:
            continue
        parts.append(part)
    if total > MAX_KEPT:
        return None
    return parts


def cap(text):
    return text[:1].upper() + text[1:]


def collect(dirs):
    owners_all = set()
    users = collections.defaultdict(set)
    kinds = collections.defaultdict(set)
    copies = {}
    for d in dirs:
        d, _, field = d.partition("@")
        for p in sorted(pathlib.Path(d).rglob("*.md")):
            owner = owner_of(p, field or "0")
            rest = p.name.partition("__")[2]
            if rest and copies.setdefault(rest, owner) != owner:
                continue
            owners_all.add(owner)
            for s in sentences(p.read_text(encoding="utf-8", errors="replace")):
                parts = frame_of(s)
                if not parts:
                    continue
                keys = {("sentence", cap(", ".join(parts)) + "."), ("end", parts[-1] + ".")}
                keys |= {("link", cap(part) + ",") for part in parts[:-1]}
                for key in keys:
                    users[key].add(owner)
                    kinds[key].add(s)
    counts = {key: min(len(who), len(kinds[key])) for key, who in users.items()}
    return len(owners_all), counts, kinds


def main(argv):
    out_path = pathlib.Path(argv[0])
    groups = {}
    for arg in argv[1:]:
        label, _, dirs = arg.partition("=")
        groups[label] = collect(dirs.split(","))
        print(f"{label}: 所有者 {groups[label][0]}", file=sys.stderr)
    frames = set()
    for total, counts, _ in groups.values():
        frames |= {f for f, n in counts.items() if n >= OWNERS_MIN and n / total >= SHARE_MIN}
    lines = ["# research/phrases/frames_en.py が出力した。手で編集しない。",
             "# `…` は、具体的な語句を置き換えた箇所である。`do` は命令の動詞を代表する。",
             "# kind は、sentence が文の全体の型、link が文末でない節（つなぎ方）、end が最後の節である。",
             "# share.<タイプ> は、そのドキュメントタイプの所有者のうち、この型を使う所有者の割合である。",
             "# 所有者の数: " + "、".join(f"{label} {g[0]}" for label, g in groups.items()), ""]

    def best(frame):
        return max(g[1].get(frame, 0) / g[0] for g in groups.values())

    order = sorted(frames, key=lambda f: (f[0], -best(f), f))
    for frame in order:
        lines += ["[[frame]]", f'kind = "{frame[0]}"', f'text = "{frame[1]}"']
        for label, (total, counts, _) in groups.items():
            n = counts.get(frame, 0)
            if n >= OWNERS_MIN:
                lines.append(f"share.{label} = {n / total:.3f}")
        lines.append("")
    out_path.write_text("\n".join(lines), encoding="utf-8")
    print(f"型 {len(frames)} 件", file=sys.stderr)
    samples = os.environ.get("FRAMES_SAMPLES")
    if samples:
        with open(samples, "w", encoding="utf-8") as f:
            for frame in order:
                f.write(f"{frame[0]} {frame[1]}\n")
                for label, (_, _, kinds) in groups.items():
                    for sentence in sorted(kinds.get(frame, ()))[:3]:
                        f.write(f"  [{label}] {sentence}\n")


if __name__ == "__main__":
    main(sys.argv[1:])
