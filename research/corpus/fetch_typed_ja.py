"""日本語の決定の記録と設計文書を、説明文が日本語のリポジトリから広く探す。

fetch_pre_llm_ja.py のコード検索は日付で絞り込めず、fetch_snowball_ja.py は所有者の一覧に
依存する。このスクリプトは、リポジトリの検索で説明文に日本語の語を含むリポジトリを
作成日で絞り込んで集め、基準日 2022-11-30 より前の最後のコミットの時点のツリーから、
決定の記録と設計文書の経路にある日本語の Markdown を取得する。

リポジトリの検索は1つの条件で 1,000 件までしか返さない。そのため、語と作成年の組ごとに
検索して、候補を増やす。候補は語の順に並べ、先頭から MAX_REPOS 件までを確認する。
文書に関わる語を先に置いてあるため、収率の高い候補から確認することになる。

候補の一覧は `<出力先>/candidates.tsv` に保存し、次の実行ではそれを読む。
確認を終えたリポジトリは `<出力先>/done.txt` に記録し、中断した実行を再開できるようにする。

種別は経路から決める。ブログの記事を避けるため、経路に posts か blog を含む文書は対象にしない。

- decision: `adr`、`adrs`、`decisions` のいずれかの名前のディレクトリの下にある
- design: `design`、`designs`、`design-doc`、`design-docs`、`設計` を名前に含むディレクトリの下にあるか、
  ファイル名に「設計」を含む

翻訳を除外するため、フォークと、名前か説明に翻訳を示す語があるリポジトリは対象にしない。
1つのリポジトリから取る文書は、種別ごとに PER_REPO 件までとする。

provenance.tsv に、リポジトリ、経路、コミット、日付、許諾、種別を記録する。
取得した文書は再配布しない。

使い方: python3 -I fetch_typed_ja.py <出力先>
"""

import json
import pathlib
import re
import subprocess
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

CUTOFF = "2022-11-30"
WORDS = ["設計", "仕様", "アーキテクチャ", "ドキュメント", "システム", "サービス", "ライブラリ", "ツール",
         "アプリ", "開発", "管理", "サンプル"]
YEARS = range(2016, 2023)
SEARCH_PAGES = 3
MAX_REPOS = 3000
PER_REPO = 8
DOC_MIN = 400
PROSE_MIN = 200
KANA_MIN = 300
HAN_KANA_RATIO = 10
TRANSLATED = re.compile(r"翻訳|和訳|日本語訳|邦訳|translat|l10n|i18n|[-_.]ja$|[-_]jp$|^ja[-_.]", re.I)
DECISION = re.compile(r"(^|/)(adrs?|decisions?|architecture[-_]decisions?[-_]?records?)/[^/]+\.md$", re.I)
DESIGN = re.compile(r"(^|/)[^/]*(designs?|design[-_]docs?|設計)[^/]*/[^/]+\.md$|設計[^/]*\.md$", re.I)
SKIP = re.compile(r"posts|blog|node_modules|vendor/|template|\.github/", re.I)
KANA = re.compile(r"[぀-ヿ]")
HAN = re.compile(r"[一-鿿]")


def api(path, pause=0.0):
    out = subprocess.run(["gh", "api", "-X", "GET", path], capture_output=True, text=True, check=False)
    time.sleep(pause)
    if out.returncode != 0:
        return None
    try:
        return json.loads(out.stdout)
    except json.JSONDecodeError:
        return None


def acceptable(src):
    kana = len(KANA.findall(src))
    han = len(HAN.findall(src))
    prose = len(re.sub(r"\s", "", re.sub(r"```.*?```", "", src, flags=re.S)))
    return len(src) >= DOC_MIN and prose >= PROSE_MIN and kana >= KANA_MIN and han <= kana * HAN_KANA_RATIO


def kind_of(path):
    if SKIP.search(path):
        return None
    if DECISION.search(path):
        return "decision"
    if DESIGN.search(path):
        return "design"
    return None


def raw(full, sha, path):
    url = f"https://raw.githubusercontent.com/{full}/{sha}/{urllib.parse.quote(path)}"
    for _ in range(3):
        try:
            with urllib.request.urlopen(url, timeout=30) as res:
                return res.read().decode("utf-8")
        except UnicodeDecodeError:
            return None
        except urllib.error.HTTPError as err:
            if err.code == 404:
                return None
            time.sleep(3)
        except (urllib.error.URLError, TimeoutError):
            time.sleep(3)
    return None


def main(argv):
    out_dir = pathlib.Path(argv[0])
    out_dir.mkdir(parents=True, exist_ok=True)
    listing = out_dir / "candidates.tsv"
    repos = {}
    if listing.exists():
        for line in listing.read_text(encoding="utf-8").splitlines():
            full, license_id = line.split("\t")
            repos[full] = license_id
    else:
        for word in WORDS:
            for year in YEARS:
                high = min(f"{year + 1}-01-01", CUTOFF)
                q = urllib.parse.quote(f"{word} in:description created:{year}-01-01..{high} fork:false")
                for page in range(1, SEARCH_PAGES + 1):
                    got = api(f"search/repositories?q={q}&sort=stars&order=desc&per_page=100&page={page}",
                              pause=2.5)
                    if not got or not got.get("items"):
                        break
                    for r in got["items"]:
                        if TRANSLATED.search(r["name"]) or TRANSLATED.search(r.get("description") or ""):
                            continue
                        repos.setdefault(r["full_name"], (r.get("license") or {}).get("spdx_id") or "NONE")
            print(f"{word}: 候補のリポジトリ {len(repos)} 件", file=sys.stderr, flush=True)
        listing.write_text("".join(f"{k}\t{v}\n" for k, v in repos.items()), encoding="utf-8")
    done_file = out_dir / "done.txt"
    done = set(done_file.read_text(encoding="utf-8").split()) if done_file.exists() else set()
    provenance = out_dir / "provenance.tsv"
    if not provenance.exists():
        provenance.write_text("repo\tpath\tsha\tdate\tlicense\tkind\n", encoding="utf-8")
    rows = []
    for number, (full, license_id) in enumerate(list(repos.items())[:MAX_REPOS], 1):
        if full in done:
            continue
        with done_file.open("a", encoding="utf-8") as f:
            f.write(full + "\n")
        commits = api(f"repos/{full}/commits?per_page=1&until={CUTOFF}T00:00:00Z", pause=0.7)
        if not commits:
            continue
        sha = commits[0]["sha"]
        date = commits[0]["commit"]["committer"]["date"]
        tree = api(f"repos/{full}/git/trees/{sha}?recursive=1", pause=0.7)
        if not tree:
            continue
        taken = {"decision": 0, "design": 0}
        for t in sorted(tree.get("tree", []), key=lambda t: t["path"]):
            if t["type"] != "blob" or t.get("size", 0) < DOC_MIN:
                continue
            kind = kind_of(t["path"])
            if kind is None or taken[kind] >= PER_REPO:
                continue
            src = raw(full, sha, t["path"])
            if src is None or not acceptable(src):
                continue
            dest = out_dir / kind
            dest.mkdir(parents=True, exist_ok=True)
            name = f"{full.replace('/', '__')}__{t['path'].replace('/', '_')}"[:200]
            if not name.endswith(".md"):
                name += ".md"
            (dest / name).write_text(src, encoding="utf-8")
            rows.append((full, t["path"], sha, date, license_id, kind))
            with provenance.open("a", encoding="utf-8") as f:
                f.write("\t".join(rows[-1]) + "\n")
            taken[kind] += 1
        if number % 200 == 0:
            print(f"{number} 件目まで: 採用した文書 {len(rows)} 件", file=sys.stderr, flush=True)
    kinds = {}
    for row in rows:
        kinds[row[5]] = kinds.get(row[5], 0) + 1
    print(f"候補のリポジトリ {len(repos)} 件、この実行で採用した文書 {len(rows)} 件 {kinds}、"
          f"リポジトリ {len({r[0] for r in rows})} 件")


if __name__ == "__main__":
    main(sys.argv[1:])
