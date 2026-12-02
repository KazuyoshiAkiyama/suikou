"""ドキュメントタイプごとに、人間の文書でよく使われる見出しとタイトルを取り出す。

見出しは Markdown の ATX 見出し（`#` で始まる行）である。タイトルは、フロントマターの `title:` か、
ほかの見出しより前にある最初のレベル1の見出しである。コードブロックの中の行は対象にしない。

見出しとタイトルは、次の形で数える。

- そのままの形（kind は `heading`、`title`）。「概要」「インストール」「使い方」のように、
  多くの文書が同じ文字列を使う。
- 末尾の形（`heading_tail`、`title_tail`）。日本語は、末尾の2文字から MAX_TAIL 文字までを残して、
  前を `〜` に置き換える（「〜の設定」「〜について」「〜してみた」）。短い形と、それを含む長い形の
  所有者の数がほぼ同じ場合は、長い形だけを残す。カタカナの単語の途中で切れる形は数えない。
  英語は最後の1語と2語を残す（"… overview"）。
- 先頭の形（`heading_head`、`title_head`）。英語は先頭の1語から3語までを残す（"How to …"、"Using …"）。
  日本語は、先頭のひらがなの連なり（「なぜ〜」）と、先頭の隅付き括弧（「【〜】〜」）を残す。

数える前に、番号（「1.」「手順 1：」「Step 1:」「第1章」）、アンカー、リンク、強調の記号、絵文字を除く。
英語は小文字にそろえる。

数え方は `extract_ja.py` と同じである。形ごとに、それを使う所有者を数える。複製された文書を1と数える
ために、形を持つ見出しの種類も数えて、所有者の数と種類の数の小さい方を使う。そのままの形は、
種類が1つであるため、所有者の数を使う。

出力は、いずれかのドキュメントタイプで所有者の SHARE_MIN 以上かつ OWNERS_MIN 人以上が使う形である。
形ごとに、ドキュメントタイプごとの所有者の割合を `share.<タイプ>` に書く。

使い方:
  python3 -I research/phrases/headings.py <ja|en> <出力する TOML> <タイプ>=<ディレクトリ>[@欄][,...] ...
"""

import collections
import pathlib
import re
import sys

SHARE_MIN = 0.05
# タイトルは文書ごとに内容が違い、同じ形に集まりにくい。
TITLE_SHARE_MIN = 0.01
MAX_TAIL = 7
NESTED = 0.8
OWNERS_MIN = 5
MAX_CHARS = 40
TRANSLATED = re.compile(r"ja-JP|l10n|i18n|translat|docs\.scala-lang|vuejs-jp|-ja__|_ja_docs|site_ja_", re.I)
FENCE = re.compile(r"^\s*(```|~~~)")
ATX = re.compile(r"^(#{1,6})\s+(.*?)\s*#*\s*$")
NUMBER = re.compile(
    r"^(?:(?:手順|ステップ|step|chapter|part|section)\s*\d+\s*[:：.．]?\s*"
    r"|第\s*\d+\s*[章節部回]\s*[:：]?\s*"
    r"|[\d０-９]+(?:[.\-．][\d０-９]+)*[.．)）:：、]?\s*"
    r"|[（(][\d０-９]+[)）]\s*|[①-⑳]\s*)", re.I)
HIRAGANA_HEAD = re.compile(r"^([ぁ-ん]{2,5})([^ぁ-ん].*)$")
JAPANESE = re.compile(r"[ぁ-んァ-ヶ一-鿿]")
KATAKANA = re.compile(r"[ァ-ヶー]")


def clean(text):
    text = re.sub(r"\{#[^}]*\}\s*$", "", text)
    text = re.sub(r"!\[[^\]]*\]\([^)]*\)", "", text)
    text = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", text)
    text = re.sub(r"<[^>]+>", "", text)
    text = re.sub(r"[`*_]", "", text)
    text = re.sub(r":[a-z0-9_+-]+:", "", text)
    text = re.sub(r"[\U0001F000-\U0001FFFF☀-➿️]", "", text)
    text = text.strip().strip("\"'「」")
    text = NUMBER.sub("", text).strip()
    return re.sub(r"\s+", " ", text)


def parts(src):
    """タイトルと見出しの一覧を返す。"""
    title = None
    headings = []
    lines = src.split("\n")
    start = 0
    if lines and lines[0].strip() == "---":
        for n, line in enumerate(lines[1:], 1):
            if line.strip() == "---":
                start = n + 1
                break
            m = re.match(r"^title:\s*(.+)$", line)
            if m:
                title = clean(m.group(1))
    fenced = False
    for line in lines[start:]:
        if FENCE.match(line):
            fenced = not fenced
            continue
        if fenced:
            continue
        m = ATX.match(line)
        if not m:
            continue
        text = clean(m.group(2))
        if not text:
            continue
        if title is None and not headings and len(m.group(1)) == 1:
            title = text
        else:
            headings.append(text)
    return title, headings


def forms(text, lang):
    """見出しから、そのままの形と、末尾の形と、先頭の形を返す。"""
    out = []
    if len(text) > MAX_CHARS:
        return out
    if lang == "ja":
        if not JAPANESE.search(text):
            return out
        out.append(("", text))
        for n in range(2, min(MAX_TAIL, len(text) - 2) + 1):
            # カタカナの単語の途中で切れた形は数えない（「〜ストール」）。
            if KATAKANA.match(text[-n]) and KATAKANA.match(text[-n - 1]):
                continue
            if JAPANESE.search(text[-n:]):
                out.append(("_tail", "〜" + text[-n:]))
        if re.match(r"^【[^】]+】.+", text):
            out.append(("_head", "【〜】〜"))
        m = HIRAGANA_HEAD.match(text)
        if m:
            out.append(("_head", m.group(1) + "〜"))
    else:
        if JAPANESE.search(text):
            return out
        text = text.lower()
        words = text.split(" ")
        out.append(("", text))
        if len(words) >= 2:
            out.append(("_tail", "… " + words[-1]))
            out.append(("_head", words[0] + " …"))
        if len(words) >= 3:
            out.append(("_head", " ".join(words[:2]) + " …"))
            out.append(("_tail", "… " + " ".join(words[-2:])))
        if len(words) >= 4:
            out.append(("_head", " ".join(words[:3]) + " …"))
    return out


def owner_of(path, field):
    if field == "file":
        return path.name
    cells = path.name.split("__")
    n = int(field)
    return cells[n] if len(cells) > n else path.name


def collect(dirs, lang):
    owners_all = set()
    users = collections.defaultdict(set)
    kinds = collections.defaultdict(set)
    copies = {}
    for d in dirs:
        d, _, field = d.partition("@")
        for p in sorted(pathlib.Path(d).rglob("*.md")):
            if lang == "ja" and TRANSLATED.search(str(p)):
                continue
            owner = owner_of(p, field or "0")
            # フォークされたリポジトリの同じ文書は、最初の所有者だけを数える。
            rest = p.name.partition("__")[2]
            if rest and copies.setdefault(rest, owner) != owner:
                continue
            owners_all.add(owner)
            title, headings = parts(p.read_text(encoding="utf-8", errors="replace"))
            found = [("heading", h) for h in headings]
            if title:
                found.append(("title", title))
            for kind, text in found:
                for suffix, form in forms(text, lang):
                    key = (kind + suffix, form)
                    users[key].add(owner)
                    kinds[key].add(text.lower())
    counts = {}
    for key, who in users.items():
        exact = key[0] in ("heading", "title")
        counts[key] = len(who) if exact else min(len(who), len(kinds[key]))
    # 短い末尾の形は、それを含む長い形とほぼ同じ所有者が使う場合に除く。
    longer = collections.defaultdict(int)
    if lang == "ja":
        for (kind, form), n in counts.items():
            if kind.endswith("_tail") and len(form) > 3:
                child = (kind, "〜" + form[2:])
                longer[child] = max(longer[child], n)
    for key, n in longer.items():
        if key in counts and n >= counts[key] * NESTED:
            counts[key] = 0
    return len(owners_all), counts


def main(argv):
    lang = argv[0]
    out_path = pathlib.Path(argv[1])
    groups = {}
    for arg in argv[2:]:
        label, _, dirs = arg.partition("=")
        groups[label] = collect(dirs.split(","), lang)
        print(f"{label}: 所有者 {groups[label][0]}", file=sys.stderr)
    keys = set()
    for total, counts in groups.values():
        keys |= {k for k, n in counts.items() if n >= OWNERS_MIN
                 and n / total >= (TITLE_SHARE_MIN if k[0].startswith("title") else SHARE_MIN)}
    lines = ["# research/phrases/headings.py が出力した。手で編集しない。",
             "# kind は、heading が見出し、title がタイトルである。`_tail` は末尾の形、`_head` は先頭の形である。",
             "# `〜`（英語は `…`）は、具体的な語句を置き換えた箇所である。英語は小文字にそろえている。",
             "# share.<タイプ> は、そのドキュメントタイプの所有者のうち、この形を使う所有者の割合である。",
             "# 所有者の数: " + "、".join(f"{label} {g[0]}" for label, g in groups.items()), ""]

    def best(key):
        return max(g[1].get(key, 0) / g[0] for g in groups.values())

    for key in sorted(keys, key=lambda k: (k[0], -best(k), k)):
        text = key[1].replace("\\", "\\\\").replace('"', '\\"')
        lines += ["[[heading]]", f'kind = "{key[0]}"', f'text = "{text}"']
        for label, (total, counts) in groups.items():
            n = counts.get(key, 0)
            if n >= OWNERS_MIN:
                lines.append(f"share.{label} = {n / total:.3f}")
        lines.append("")
    out_path.write_text("\n".join(lines), encoding="utf-8")
    print(f"形 {len(keys)} 件", file=sys.stderr)


if __name__ == "__main__":
    main(sys.argv[1:])
