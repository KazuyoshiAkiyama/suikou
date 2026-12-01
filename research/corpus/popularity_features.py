"""人気の違う文書の集まりを、書き方の特徴で比べる。

人気の高い文書は長い。長さの影響を除くために、地の文の字数（コードブロックを除いた
空白以外の字数）が MIN_CHARS 以上 MAX_CHARS 未満の文書だけを比べる。

文書ごとに次の特徴を出して、集まりごとに中央値か、該当する文書の割合を並べる。

- 地の文の字数（範囲で絞る前の全文書の中央値）
- 導入: 標題の次から最初の見出しまでに地の文がある文書の割合と、その字数
- 見出し: 地の文 1,000 字あたりの数
- コード: コードブロックの行が全体の行に占める割合と、コードブロックを持つ文書の割合
- 箇条書き: 箇条書きの行が、コードブロックを除いた行に占める割合
- 図と表: 画像、表、リンクを持つ文書の割合と、1,000 字あたりのリンクの数
- 文の長さ: 句点で区切った文の字数の中央値
- 段落の長さ: 地の文の段落の字数の中央値
- 締めの節: 見出しに「まとめ」「おわりに」「最後に」「結論」のいずれかを持つ文書の割合
- 導入の節: 見出しに「はじめに」「概要」「背景」「目的」のいずれかを持つ文書の割合
- 参考の節: 見出しに「参考」「参照」のいずれかを持つ文書の割合

使い方:
  python3 -I research/corpus/popularity_features.py <名前>=<ディレクトリ> ...
  python3 -I research/corpus/popularity_features.py --list <名前>=<ファイルの一覧> ...
"""
import pathlib
import re
import statistics
import sys

MIN_CHARS = 1500
MAX_CHARS = 6000
FENCE = re.compile(r"^\s{0,3}(```|~~~)")
HEADING = re.compile(r"^#{1,6}\s+(.*)")
LIST = re.compile(r"^\s*([-*+]|\d+[.)])\s+")


def features(src):
    titled = src.startswith("---\n")
    src = re.sub(r"\A---\n.*?\n---\n", "", src, flags=re.S)
    lines = src.splitlines()
    in_code = False
    code_lines = 0
    blocks = 0
    kept = []
    for line in lines:
        if FENCE.match(line):
            in_code = not in_code
            blocks += in_code
            code_lines += 1
            continue
        if in_code:
            code_lines += 1
        else:
            kept.append(line)
    headings = [m.group(1) for m in map(HEADING.match, kept) if m]
    prose_lines = [l for l in kept if l.strip() and not HEADING.match(l) and not LIST.match(l)
                   and not l.lstrip().startswith(("|", "!", ">", ":::", "<"))]
    chars = len(re.sub(r"\s", "", "".join(l for l in kept if not HEADING.match(l))))
    # 文書が標題の見出しから始まる場合は、標題の次から最初の見出しまでを導入とする。
    # フロントマターを持つ文書は標題をそこに持つため、先頭の見出しを標題として扱わない。
    lead = []
    body = list(kept)
    while body and not body[0].strip():
        body.pop(0)
    if body and HEADING.match(body[0]) and not titled:
        body.pop(0)
    for line in body:
        if HEADING.match(line):
            break
        if line in prose_lines:
            lead.append(line)
    lead_chars = len(re.sub(r"\s", "", "".join(lead)))
    text = "\n".join(kept)
    paragraphs = [len(re.sub(r"\s", "", p)) for p in re.split(r"\n\s*\n", "\n".join(
        l if l in prose_lines else "" for l in kept)) if p.strip()]
    sentences = [len(s) for s in re.split(r"[。！？\n]", "".join(prose_lines)) if len(s) >= 5]
    links = len(re.findall(r"(?<!!)\[[^\]]+\]\([^)]+\)", text))
    nonblank = [l for l in kept if l.strip()]
    joined = " ".join(headings)
    return {
        "chars": chars,
        "lead": lead_chars > 0,
        "lead_chars": lead_chars,
        "headings_per_1k": 1000 * len(headings) / max(chars, 1),
        "code_share": code_lines / max(len(lines), 1),
        "has_code": blocks > 0,
        "list_share": sum(1 for l in nonblank if LIST.match(l)) / max(len(nonblank), 1),
        "has_image": bool(re.search(r"!\[[^\]]*\]\(|<img ", text)),
        "has_table": bool(re.search(r"^\|.*\|\s*$\n^\|[\s:|-]+\|\s*$", text, flags=re.M)),
        "links_per_1k": 1000 * links / max(chars, 1),
        "sentence": statistics.median(sentences) if sentences else 0,
        "paragraph": statistics.median(paragraphs) if paragraphs else 0,
        "closing": bool(re.search(r"まとめ|おわりに|終わりに|最後に|結論", joined)),
        "opening": bool(re.search(r"はじめに|始めに|概要|背景|目的", joined)),
        "references": bool(re.search(r"参考|参照", joined)),
    }


ROWS = [
    ("導入がある", "lead", "share"), ("導入の字数", "lead_chars", "median"),
    ("見出し（1,000 字あたり）", "headings_per_1k", "median"),
    ("コードブロックがある", "has_code", "share"), ("コードの行の割合", "code_share", "median"),
    ("箇条書きの行の割合", "list_share", "median"),
    ("画像がある", "has_image", "share"), ("表がある", "has_table", "share"),
    ("リンク（1,000 字あたり）", "links_per_1k", "median"),
    ("文の字数", "sentence", "median"), ("段落の字数", "paragraph", "median"),
    ("導入の節がある", "opening", "share"), ("締めの節がある", "closing", "share"),
    ("参考の節がある", "references", "share"),
]


def main(argv):
    listed = argv and argv[0] == "--list"
    groups = []
    for arg in argv[1:] if listed else argv:
        label, _, where = arg.partition("=")
        if listed:
            files = [pathlib.Path(l) for l in pathlib.Path(where).read_text().splitlines() if l]
        else:
            files = sorted(pathlib.Path(where).rglob("*.md"))
        every = [features(p.read_text(encoding="utf-8", errors="replace")) for p in files]
        band = [f for f in every if MIN_CHARS <= f["chars"] < MAX_CHARS]
        groups.append((label, every, band))
    print("| 特徴 | " + " | ".join(label for label, _, _ in groups) + " |")
    print("|---|" + "---|" * len(groups))
    print("| 文書（全体） | " + " | ".join(str(len(e)) for _, e, _ in groups) + " |")
    print("| 地の文の字数の中央値（全体） | "
          + " | ".join(f"{statistics.median(f['chars'] for f in e):.0f}" for _, e, _ in groups) + " |")
    print(f"| 文書（{MIN_CHARS} 字以上 {MAX_CHARS} 字未満） | " + " | ".join(str(len(b)) for _, _, b in groups) + " |")
    for name, key, how in ROWS:
        cells = []
        for _, _, band in groups:
            if how == "share":
                cells.append(f"{100 * sum(1 for f in band if f[key]) / len(band):.1f}%")
            else:
                value = statistics.median(f[key] for f in band)
                cells.append(f"{value:.2f}" if value < 10 else f"{value:.0f}")
        print(f"| {name} | " + " | ".join(cells) + " |")


if __name__ == "__main__":
    main(sys.argv[1:])
