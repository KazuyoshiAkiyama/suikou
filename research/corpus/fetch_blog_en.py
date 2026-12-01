"""個人や組織のブログのリポジトリから、LLM の普及より前に書かれた英語の記事を集める。

`column` タイプの英語の閾値を決めるための、人間が書いた気軽な記事のコーパスである。
静的サイトのブログは、記事を `_posts/` や `content/posts/` に Markdown で置く。
リポジトリの検索で名前に github.io か blog を含むものをスターの多い順に探し、
基準日 2022-11-30 より前の最後のコミットの時点の記事を取得する。

英語の記事だけを採用する。英字以外の文字（仮名、漢字、ハングル、キリル文字）が
NON_LATIN_MAX 字を超える記事は対象にしない。コードブロックを除いた地の文が
WORDS_MIN 語以上の記事に限る。1つのリポジトリから取る記事は PER_REPO 件までとし、
経路の順に等間隔で選ぶ。

出力は `<出力先>/<所有者>__<リポジトリ>__<ファイル名>` の名前で書く。provenance.tsv に、
リポジトリ、経路、コミット、日付、スターの数を記録する。取得した文書は再配布しない。

使い方: python3 -I fetch_blog_en.py <出力先>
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
QUERIES = ["github.io in:name", "blog in:name"]
SEARCH_PAGES = 4
PER_REPO = 5
WORDS_MIN = 300
NON_LATIN_MAX = 30
POSTS = re.compile(r"(^|/)(_posts|content/posts?|content/blog|posts|blog)/[^/]+(/index)?\.(md|markdown)$")
NON_LATIN = re.compile(r"[぀-ヿ一-鿿가-힯Ѐ-ӿ]")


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
    prose = re.sub(r"```.*?```", "", src, flags=re.S)
    return len(re.findall(r"[A-Za-z]+", prose)) >= WORDS_MIN and len(NON_LATIN.findall(src)) <= NON_LATIN_MAX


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
    repos = {}
    for query in QUERIES:
        q = urllib.parse.quote(f"{query} created:<{CUTOFF} fork:false")
        for page in range(1, SEARCH_PAGES + 1):
            got = api(f"search/repositories?q={q}&sort=stars&order=desc&per_page=100&page={page}", pause=3)
            if not got or not got.get("items"):
                break
            for r in got["items"]:
                repos.setdefault(r["full_name"], r["stargazers_count"])
    rows = []
    for full, stars in repos.items():
        commits = api(f"repos/{full}/commits?per_page=1&until={CUTOFF}T00:00:00Z")
        if not commits:
            continue
        sha = commits[0]["sha"]
        date = commits[0]["commit"]["committer"]["date"]
        tree = api(f"repos/{full}/git/trees/{sha}?recursive=1")
        if not tree:
            continue
        paths = sorted(t["path"] for t in tree.get("tree", [])
                       if t["type"] == "blob" and POSTS.search(t["path"]) and t.get("size", 0) >= 1500)
        step = max(1, len(paths) // (PER_REPO * 2))
        good = []
        for path in paths[::step]:
            if len(good) >= PER_REPO:
                break
            src = raw(full, sha, path)
            if src and acceptable(src):
                good.append((path, src))
        for path, src in good:
            name = f"{full.replace('/', '__')}__{path.replace('/', '_')}"[:200]
            if not name.endswith(".md"):
                name += ".md"
            (out_dir / name).write_text(src, encoding="utf-8")
            rows.append((full, path, sha, date, str(stars)))
    with (out_dir / "provenance.tsv").open("w", encoding="utf-8") as f:
        f.write("repo\tpath\tsha\tdate\tstars\n")
        for row in rows:
            f.write("\t".join(row) + "\n")
    print(f"確認したリポジトリ {len(repos)} 件、採用した文書 {len(rows)} 件、"
          f"リポジトリ {len({r[0] for r in rows})} 件")


if __name__ == "__main__":
    main(sys.argv[1:])
