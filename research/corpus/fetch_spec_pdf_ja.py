"""団体が PDF で公開する日本語の仕様書と指針を取得して、Markdown に変換する。

GitHub で探した日本語の設計文書は数が少ない。仕様書と指針は、団体が PDF で公開していることが多い。
このスクリプトは、公開のページに並ぶ PDF を取得して、見出しと本文を Markdown として書き出す。

対象は SOURCES に書いた団体である。申込みやログインを経ずに取得できて、robots.txt が取得を
禁じていないページだけを対象にする。TOPPERS プロジェクトは robots.txt で AI のクローラーを
禁じているため、対象にしない。JASPAR は取得に申込みが必要であるため、対象にしない。

基準日 2022-11-30 より前に作成された PDF だけを残す。作成日は PDF のメタデータから読む。
メタデータに作成日が無い PDF は対象にしない。同じ文書の版が複数ある場合は、基準日より前の
最後の版だけを残す。版は、ファイル名から版の表記と先頭の日付を除いた名前が同じものとして判定する。

Markdown への変換は次のとおりである。

- 見出しは PDF のしおりから取る。しおりが無い PDF は、番号で始まる短い行を見出しとして扱う。
- 本文は、ページのテキストのブロックを段落として書く。ブロックの中の改行は除く。
- ページの上端と下端にあるブロック（柱とページ番号）と、目次のページは書かない。

出力は `<出力先>/<団体>-<系列>__<ファイル名>.md` である。系列は、同じ書式で書かれた文書の
まとまりであり、計測では団体と系列の組を所有者として数える。provenance.tsv に、取得元の URL と
作成日を記録する。取得した PDF は `<出力先>/raw` に置く。取得した文書は再配布しない。

PDF の読み取りに PyMuPDF を使う。リポジトリの依存には加えず、実行のときだけ用意する。

使い方:
  uv run --no-project --with pymupdf python -I research/corpus/fetch_spec_pdf_ja.py <出力先>
"""

import html
import pathlib
import re
import sys
import time
import urllib.parse
import urllib.request

import pymupdf

CUTOFF = "20221130"
AGENT = "corpus-research-fetcher/1.0"
DELAY = 1.5
MAX_BYTES = 40_000_000
NUMBERED = re.compile(
    r"^(?:第\s*[0-9０-９一二三四五六七八九十]+\s*[章節部編]|[0-9０-９]+(?:[.．][0-9０-９]+){0,3}[.．]?[ 　]+|[（(][0-9０-９]+[)）])\s*\S")
LEADER = re.compile(r"[.．・…]{6,}")
JAPANESE = re.compile(r"[ぁ-んァ-ヶ一-鿿]")

# 団体、PDF を探すページ、対象にしない URL の正規表現、系列の決め方。
SOURCES = [
    {
        "org": "echonet",
        "pages": [
            "https://echonet.jp/spec_g/",
            "https://echonet.jp/spec_v114_lite/",
            "https://echonet.jp/spec_old_lite/",
            "https://echonet.jp/spec_object_rr4/",
            "https://echonet.jp/el_design_guide_4th/",
            "https://echonet.jp/web_api_guideline/",
        ],
        "skip": r"_en[_./]|/en/|reviewsheet|list_code|_e\.pdf",
        # 機器ごとの仕様書は同じ書式であるため、ディレクトリを系列とする。
        "series": r"/Standard/([^/]+)/",
    },
    {
        "org": "digital",
        "pages": ["https://www.digital.go.jp/resources/standard_guidelines"],
        "skip": r"_en\.pdf|english",
        "series": None,
    },
    {
        "org": "ipa",
        "pages": ["https://www.ipa.go.jp/archive/digital/iot-en-ci/jyouryuu/hikinou/ent03-b.html"],
        "skip": r"_en\.pdf",
        "series": None,
    },
    {
        "org": "sessame",
        "pages": ["https://www.sessame.jp/workinggroup/WorkingGroup2/POT_Specification.htm"],
        "skip": r"$^",
        "series": None,
    },
]


def get(url):
    req = urllib.request.Request(url, headers={"User-Agent": AGENT})
    time.sleep(DELAY)
    try:
        with urllib.request.urlopen(req, timeout=90) as res:
            return res.read(MAX_BYTES + 1)
    except OSError as err:
        print(f"取得できない: {url} {err}", file=sys.stderr)
        return None


def links(page_url):
    raw = get(page_url)
    if raw is None:
        return []
    src = raw.decode("utf-8", errors="replace")
    out = []
    for href, text in re.findall(r'<a[^>]*href="([^"]+\.(?:pdf|PDF))"[^>]*>(.*?)</a>', src, flags=re.S | re.I):
        url = urllib.parse.urljoin(page_url, html.unescape(href))
        label = re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", "", text))).strip()
        out.append((url, label))
    return out


def stem_of(url):
    return pathlib.PurePosixPath(urllib.parse.unquote(urllib.parse.urlparse(url).path)).stem


def version_free(stem):
    # 版の表記（Ver.1.14、v101）と先頭の日付だけを除く。文書の番号（第2部の 02 など）は残す。
    name = re.sub(r"(?i)(?:ver|v)[._ ]?[0-9]+(?:[._][0-9]+)*", "", stem)
    name = re.sub(r"^[0-9]{6,8}[_-]?", "", name)
    name = re.sub(r"[._()（）\- ]", "", name)
    return name.lower() or stem.lower()


def safe(name):
    return re.sub(r"[^0-9A-Za-zぁ-んァ-ヶ一-鿿.-]+", "-", name).strip("-")


def created(doc):
    m = re.search(r"(\d{8})", doc.metadata.get("creationDate") or "")
    return m.group(1) if m else None


def paragraph(block):
    lines = [line.strip() for line in block.split("\n") if line.strip()]
    out = ""
    for line in lines:
        # 日本語の行は空白を入れずに繋ぐ。英数字で終わる行と英数字で始まる行の間には空白を入れる。
        if out and re.match(r"[0-9A-Za-z]", line) and re.search(r"[0-9A-Za-z,.]$", out):
            out += " "
        out += line
    return out


def to_markdown(doc, title):
    toc = {}
    for level, text, page in doc.get_toc():
        text = re.sub(r"\s+", " ", text).strip()
        if text:
            toc.setdefault(page, []).append((level, text))
    has_toc = bool(toc)
    out = [f"# {title}", ""]
    known = {re.sub(r"\s+", "", t) for items in toc.values() for _, t in items}
    for number, page in enumerate(doc, 1):
        blocks = [b for b in page.get_text("blocks") if b[6] == 0]
        texts = [b[4] for b in blocks]
        # 目次のページは、点線で見出しとページ番号を結ぶ行が並ぶ。
        if sum(1 for t in texts if LEADER.search(t)) >= 3:
            continue
        for level, text in toc.get(number, []):
            out += ["#" * min(level + 1, 6) + " " + text, ""]
        height = page.rect.height
        for b in sorted(blocks, key=lambda b: (b[1], b[0])):
            if b[3] < height * 0.07 or b[1] > height * 0.93:
                continue
            text = paragraph(b[4])
            if not text or not JAPANESE.search(text):
                continue
            compact = re.sub(r"\s+", "", text)
            if compact in known:
                continue
            if not has_toc and len(text) <= 40 and NUMBERED.match(text) and not text.endswith("。"):
                out += ["## " + text, ""]
                continue
            out += [text, ""]
    return "\n".join(out)


def main(argv):
    out_dir = pathlib.Path(argv[0])
    raw_dir = out_dir / "raw"
    raw_dir.mkdir(parents=True, exist_ok=True)
    kept = {}
    dropped = {"late": 0, "undated": 0, "unreadable": 0, "not_japanese": 0, "older_version": 0}
    for source in SOURCES:
        seen = set()
        for page_url in source["pages"]:
            for url, label in links(page_url):
                if url in seen or re.search(source["skip"], url, flags=re.I):
                    continue
                seen.add(url)
                stem = stem_of(url)
                raw_path = raw_dir / f"{source['org']}__{safe(stem)}.pdf"
                if not raw_path.exists():
                    data = get(url)
                    if data is None or len(data) > MAX_BYTES or not data.startswith(b"%PDF"):
                        dropped["unreadable"] += 1
                        continue
                    raw_path.write_bytes(data)
                try:
                    doc = pymupdf.open(raw_path)
                    date = created(doc)
                    if date is None:
                        dropped["undated"] += 1
                        continue
                    if date >= CUTOFF:
                        dropped["late"] += 1
                        continue
                    title = doc.metadata.get("title") or ""
                    if not JAPANESE.search(title):
                        title = label if JAPANESE.search(label) and "PDF" not in label else stem
                    text = to_markdown(doc, title)
                except Exception as err:  # noqa: BLE001 壊れた PDF は対象にしない。
                    print(f"読めない: {url} {err}", file=sys.stderr)
                    dropped["unreadable"] += 1
                    continue
                if len(JAPANESE.findall(text)) < 2000:
                    dropped["not_japanese"] += 1
                    continue
                series = version_free(stem)
                if source["series"]:
                    m = re.search(source["series"], urllib.parse.unquote(url))
                    owner = version_free(m.group(1)) if m else series
                else:
                    owner = series
                key = (source["org"], series)
                if key in kept:
                    dropped["older_version"] += 1
                    if kept[key]["date"] >= date:
                        continue
                kept[key] = {"date": date, "url": url, "text": text,
                             "name": f"{source['org']}-{safe(owner)}__{safe(stem)}.md"}
        print(f"{source['org']}: PDF {len(seen)} 件", file=sys.stderr)
    for old in out_dir.glob("*.md"):
        old.unlink()
    with (out_dir / "provenance.tsv").open("w", encoding="utf-8") as f:
        f.write("file\turl\tcreated\n")
        for item in sorted(kept.values(), key=lambda i: i["name"]):
            (out_dir / item["name"]).write_text(item["text"], encoding="utf-8")
            f.write(f"{item['name']}\t{item['url']}\t{item['date']}\n")
    print(f"採用 {len(kept)} 件、除外 {dropped}")


if __name__ == "__main__":
    main(sys.argv[1:])
