"""冗長さの候補を、ガイドラインから挙げて実測で絞る。

出発点は plainlanguage.gov の「隠れた動詞」である。動詞を名詞にすると、
それを支えるための軽い動詞が要る。英語の `conduct an analysis of` が
`analyze` に戻るのと同じ操作が、日本語の `検査を行う` と `検査する` にある。

候補は人が挙げてよい。採否は実測が決める。人間の文書より少ない候補は、
凝縮の対象にならない。

使い方: python redundancy.py <ディレクトリ> [...]
"""
import collections, pathlib, re, sys

sys.path.insert(0, str(pathlib.Path(__file__).parent))
import comma as C

PATTERNS = {
    "軽動詞（を行う）": r"[一-龠]{2,}を(行う|行い|行っ|実施す|実施し)",
    "可能の迂言（ことができ）": r"ことができ",
    "可能の迂言（が可能）": r"(が|は)可能(である|です|だ|になる|となる)",
    "という": r"という",
    "に関する・に対する": r"(に関する|に関して|についての|に対する)",
    "において・における": r"(において|における|にあたって)",
    "を実現する・を提供する": r"[一-龠]{2,}を(実現|提供|保持|保証)す",
    "重言": r"(まず最初|あらかじめ予|必ず必要|約[0-9]+程度)",
    "名詞化（の実施・の処理）": r"の(実施|処理|実行|作成|設定)(を|が|は)",
}


def scan(d):
    chars = 0
    found = collections.Counter()
    for p in sorted(pathlib.Path(d).rglob("*.md")):
        try:
            body = C.prose(p.read_text(encoding="utf-8", errors="ignore"))
        except Exception:
            continue
        if len(body) < 200:
            continue
        chars += len(body)
        for name, pat in PATTERNS.items():
            found[name] += len(re.findall(pat, body))
    return chars, found


def main():
    targets = sys.argv[1:]
    rows = {t: scan(t) for t in targets}
    head = "".join("%10s" % pathlib.Path(t).name[:9] for t in targets)
    print("%-26s%s" % ("候補（万字あたり）", head))
    for name in PATTERNS:
        line = ""
        for t in targets:
            chars, found = rows[t]
            line += "%10.2f" % (10000 * found[name] / max(chars, 1))
        print("%-26s%s" % (name, line))


if __name__ == "__main__":
    main()
