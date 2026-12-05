"""英語の平易な語と、技術文書で使われる語の出現数を、コーパスごとに数える。

コードブロックとインラインコードは除外し、小文字にそろえて数える。

使い方: python3 -I research/lexshift/plain_verbs_en.py <ディレクトリ> [<ディレクトリ> ...]
"""
import pathlib
import re
import sys

FENCE = re.compile(r"^\s*(```|~~~)")
INLINE = re.compile(r"`[^`]*`|<[^>]+>|https?://\S+")
PAIRS = [
    ("keeps", r"\bkeeps?\b|\bkept\b", "retains / maintains / preserves", r"\b(?:retain|maintain|preserve)(?:s|ed)?\b"),
    ("holds", r"\bholds?\b|\bheld\b", "contains / stores", r"\b(?:contain|store)(?:s|ed)?\b"),
    ("carries", r"\bcarr(?:y|ies|ied)\b", "contains / includes", r"\b(?:contain|include)(?:s|d|ed)?\b"),
    ("lives in", r"\bliv(?:e|es|ed) (?:in|on|under)\b", "is located / resides / is stored", r"\b(?:located|resides?|stored) (?:in|on|under)\b"),
    ("picks", r"\bpick(?:s|ed)?\b", "selects / chooses", r"\b(?:select|choose)(?:s|ed)?\b|\bchose\b"),
    ("says", r"\bsa(?:y|ys|id)\b", "states / specifies / indicates", r"\b(?:state|specif|indicate)(?:s|d|y|ies|ied)\b"),
    ("shows", r"\bshow(?:s|ed|n)?\b", "displays", r"\bdisplay(?:s|ed)?\b"),
    ("gives", r"\bgiv(?:e|es|en)\b|\bgave\b", "provides", r"\bprovide(?:s|d)?\b"),
    ("stays", r"\bstay(?:s|ed)?\b", "remains", r"\bremain(?:s|ed)?\b"),
    ("asks", r"\bask(?:s|ed)?\b", "prompts / requests", r"\b(?:prompt|request)(?:s|ed)?\b"),
    ("refuses", r"\brefus(?:e|es|ed)\b", "rejects", r"\breject(?:s|ed)?\b"),
    ("ends", r"\bend(?:s|ed)\b", "terminates / completes", r"\b(?:terminate|complete)(?:s|d)?\b"),
    ("comes from", r"\bc(?:o|a)mes? from\b", "is derived from / originates", r"\bderived from\b|\boriginat(?:e|es|ed)\b"),
    ("by hand", r"\bby hand\b", "manually", r"\bmanually\b"),
    ("the whole", r"\bthe whole\b", "the entire", r"\bthe entire\b"),
    ("with no", r"\bwith no\b", "without", r"\bwithout\b"),
    ("so (clause)", r"[,;] so (?:the|a|it|that|you|this)\b", "therefore / as a result / thus", r"\b(?:therefore|as a result|thus|consequently)\b"),
    ("gets", r"\bgets?\b|\bgot\b", "receives / obtains / retrieves", r"\b(?:receive|obtain|retrieve)(?:s|d|ed)?\b"),
    ("needs", r"\bneeds?\b", "requires", r"\brequire(?:s|d)?\b"),
    ("lets", r"\blets?\b", "allows / enables", r"\b(?:allow|enable)(?:s|d|ed)?\b"),
    ("checks", r"\bcheck(?:s|ed)?\b", "verifies / validates", r"\b(?:verif|validat)(?:y|ies|ied|e|es|ed)\b"),
    ("makes sure", r"\bmak(?:e|es|ing) sure\b", "ensures", r"\bensur(?:e|es|ed|ing)\b"),
    ("fixes", r"\bfix(?:es|ed)?\b", "resolves / corrects", r"\b(?:resolve|correct)(?:s|d|ed)?\b"),
    ("starts", r"\bstart(?:s|ed)?\b", "begins / initiates / launches", r"\b(?:begin|initiate|launch)(?:s|d|es|ed)?\b"),
]


def body(path):
    out, fenced = [], False
    for line in path.read_text(encoding="utf-8", errors="replace").split("\n"):
        if FENCE.match(line):
            fenced = not fenced
        elif not fenced:
            out.append(INLINE.sub(" ", line).lower())
    return "\n".join(out)


def main(dirs):
    for d in dirs:
        texts = [body(p) for p in sorted(pathlib.Path(d).rglob("*.md"))]
        words = sum(len(t.split()) for t in texts)
        print(f"{d}: {len(texts)} files, {words} words")
        for plain, plain_re, formal, formal_re in PAIRS:
            p = sum(len(re.findall(plain_re, t)) for t in texts)
            f = sum(len(re.findall(formal_re, t)) for t in texts)
            share = f / (p + f) if p + f else 0.0
            print(f"  {plain}\t{p}\t{formal}\t{f}\tformal share {share:.0%}\tplain per 100k words {p / words * 1e5:.1f}")


if __name__ == "__main__":
    main(sys.argv[1:])
