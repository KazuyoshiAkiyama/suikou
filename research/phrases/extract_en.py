"""ドキュメントタイプごとに、人間の文書でよく使われる英語の言い回しを取り出す。

英語では述語が文の前半に来るため、文末ではなく文頭の単語の並びが表現の型を表す。
`This document describes` は文書の主題の示し方を、`For example,` は文のつなぎ方を表す。
日本語の文末と文頭を取り出す `extract_ja.py` に対応する。

取り出し方は次のとおりである。

1. コードブロック、表、引用、見出しを除外して、地の文と箇条書きの項目を文に分ける。
   インラインコードは `X` に、数は `N` に置き換える。
2. 文頭の 2 語から HEAD_MAX 語の並びを候補にする。小文字にそろえる。
   読点（コンマ）で終わる並びは、読点を含めて候補にする。
3. 候補ごとに、それを使う所有者（リポジトリの所有者）の数を数える。
   文書の数ではなく所有者の数で数えるのは、同じ著者の口癖と、複製された文書を1と数えるためである。
   所有者は、ファイル名を `__` で区切った先頭の欄から取る。ディレクトリの後ろに `@1` を付けると
   2番目の欄から、`@file` を付けるとファイルごとに別の所有者として数える。
   雛形の文と、名前の違うリポジトリへ複製された文書を避けるため、候補を含む文の種類も数えて、
   所有者の数と文の種類の数の小さい方を使う。
4. ドキュメントタイプごとに、所有者の SHARE_MIN 以上かつ OWNERS_MIN 人以上が使う候補を残す。
5. 1語伸ばしても所有者の数がほとんど減らない候補は、長い候補の一部として除外する。
6. いずれかのドキュメントタイプで条件を満たした候補を、ドキュメントタイプごとの所有者の割合と
   ともに出力する。ドキュメントタイプに特徴的な候補だけを選ぶことはしない。

個別の文書の文を写すことを避けるため、候補は HEAD_MAX 語までとし、
複数の所有者に共通する表現だけを出力する。

使い方:
  python3 -I research/phrases/extract_en.py <出力する TOML> <タイプ>=<ディレクトリ>[,<ディレクトリ>...] ...
"""

import collections
import pathlib
import re
import sys

HEAD_MAX = 4
SHARE_MIN = 0.05
OWNERS_MIN = 5
ABSORB = 0.85
FENCE = re.compile(r"^\s{0,3}(```|~~~)")
SKIP_LINE = re.compile(r"^\s*(#|\||>|!\[|<|:::|---|\[\^)")
LIST = re.compile(r"^\s*([-*+]|\d+[.)])\s+")
WORD = re.compile(r"[A-Za-z][A-Za-z'-]*|X|N")


def sentences(src):
    src = re.sub(r"\A---\n.*?\n---\n", "", src, flags=re.S)
    out = []
    in_code = False
    paragraph = []

    def flush():
        text = " ".join(paragraph)
        paragraph.clear()
        for s in re.split(r"(?<=[.!?])\s+(?=[A-Z`])", text):
            s = s.strip()
            if len(s) >= 20:
                out.append(s)

    for line in src.splitlines():
        if FENCE.match(line):
            in_code = not in_code
            flush()
            continue
        if in_code:
            continue
        if not line.strip() or SKIP_LINE.match(line):
            flush()
            continue
        if LIST.match(line):
            flush()
            line = LIST.sub("", line)
        line = re.sub(r"`[^`]*`", "X", line)
        line = re.sub(r"!?\[([^\]]*)\]\([^)]*\)", r"\1", line)
        line = re.sub(r"https?://\S+", "", line)
        line = re.sub(r"[*_~]", "", line)
        line = re.sub(r"\b\d[\d.,]*\b", "N", line)
        paragraph.append(line.strip())
    flush()
    return out


def owner_of(path, field):
    name = path.name
    if field == "file" or "__" not in name:
        return name
    parts = name.split("__")
    return parts[min(int(field), len(parts) - 1)]


def candidates(sentence):
    found = set()
    # 文頭の語と、その直後の区切りを順に読む。
    tokens = []
    at = 0
    for m in WORD.finditer(sentence):
        between = sentence[at:m.start()]
        if tokens and re.search(r"[^\s,]", between):
            break
        comma = "," in between
        if tokens and comma:
            tokens[-1] += ","
        tokens.append(m.group(0).lower() if m.group(0) not in ("X", "N") else m.group(0))
        at = m.end()
        if comma or len(tokens) > HEAD_MAX:
            break
    if len(tokens) > 1 and tokens[-2].endswith(","):
        tokens = tokens[:-1]
    elif at < len(sentence) and sentence[at:at + 1] == "," and tokens:
        tokens[-1] += ","
    for n in range(1, min(HEAD_MAX, len(tokens)) + 1):
        part = tokens[:n]
        # 1語だけの候補は、読点で終わる接続の表現に限る。
        if n == 1 and not part[0].endswith(","):
            continue
        if any(t.rstrip(",") in ("X", "N") for t in part):
            continue
        found.add((n, " ".join(part)))
        if part[-1].endswith(","):
            break
    return found


def collect(dirs):
    owners_all = set()
    users = collections.defaultdict(set)
    kinds = collections.defaultdict(set)
    longer = collections.defaultdict(set)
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
                found = sorted(candidates(s))
                for n, text in found:
                    users[text].add(owner)
                    kinds[text].add(s)
                for (n1, t1), (n2, t2) in zip(found, found[1:]):
                    if n2 == n1 + 1:
                        longer[t1].add(t2)
    # 文の種類が所有者より少ない候補は、同じ文の複製である。所有者を文の種類の数まで減らす。
    for text, who in users.items():
        if len(kinds[text]) < len(who):
            users[text] = set(sorted(who)[:len(kinds[text])])
    return owners_all, users, longer


def main(argv):
    out_path = pathlib.Path(argv[0])
    groups = {}
    for arg in argv[1:]:
        label, _, dirs = arg.partition("=")
        groups[label] = collect(dirs.split(","))
        print(f"{label}: 所有者 {len(groups[label][0])}", file=sys.stderr)

    def count(label, key):
        owners_all, users, longer = groups[label]
        n = len(users.get(key, ()))
        if max((len(users[t]) for t in longer.get(key, ())), default=0) >= n * ABSORB:
            return 0
        return n

    keys = set()
    for label, (owners_all, users, _) in groups.items():
        total = len(owners_all)
        keys |= {k for k in users if count(label, k) >= OWNERS_MIN and count(label, k) / total >= SHARE_MIN}

    def best(key):
        return max(len(g[1].get(key, ())) / len(g[0]) for g in groups.values())

    lines = ["# research/phrases/extract_en.py が出力した。手で編集しない。",
             "# 表現は、文頭の単語の並びである。",
             "# share.<タイプ> は、そのドキュメントタイプの所有者のうち、この表現を使う所有者の割合である。",
             "# 所有者の数: " + "、".join(f"{label} {len(g[0])}" for label, g in groups.items()), ""]
    for key in sorted(keys, key=lambda k: (-best(k), k)):
        lines += ["[[phrase]]", 'kind = "head"', f'text = "{key}"']
        for label, (owners_all, users, _) in groups.items():
            n = len(users.get(key, ()))
            if n >= OWNERS_MIN:
                lines.append(f"share.{label} = {n / len(owners_all):.3f}")
        lines.append("")
    out_path.write_text("\n".join(lines), encoding="utf-8")
    print(f"表現 {len(keys)} 件", file=sys.stderr)


if __name__ == "__main__":
    main(sys.argv[1:])
