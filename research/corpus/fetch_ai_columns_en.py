"""AI が書いた英語の記事を、Claude Code の帰属が付いたコミットから集める。

`column` タイプの英語の閾値は、人間が書いたブログの記事から決めた。検出力を確かめるには、
同じ種類の文書を AI が書いたものが要る。静的サイトのブログは記事を `_posts/` や
`content/posts/` に置くため、コミットの履歴で書き手を確かめられる。

候補は、コミット検索で帰属の文字列と blog post の語を組み合わせて探す。
記事ごとに、そのファイルを変更したコミットをすべて確かめる。すべてのコミットのメッセージが
Claude の文字列を含む記事だけを採用する。人間が書いて AI が手直しした記事を避けるためである。
AI が書いた文書かどうかは文体から推測しない。

文書の条件は fetch_blog_en.py と同じにする。1つのリポジトリから取る記事は PER_REPO 件までとする。

出力は `<出力先>/<所有者>__<リポジトリ>__<経路>` の名前で書く。provenance.tsv に、
リポジトリ、経路、確かめたコミットの数を記録する。取得した文書は再配布しない。

使い方: python3 -I fetch_ai_columns_en.py <出力先>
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

QUERIES = [
    '"Co-Authored-By: Claude" "blog post"',
    '"Co-Authored-By: Claude" "add post"',
    '"Co-Authored-By: Claude" "new post"',
    '"Co-Authored-By: Claude" "add blog"',
    '"Co-Authored-By: Claude" "write post"',
    '"Co-Authored-By: Claude" "draft post"',
    '"Co-Authored-By: Claude" article blog',
    '"Generated with Claude Code" "blog post"',
    '"Generated with Claude Code" "new post"',
]
SEARCH_PAGES = 5
PER_REPO = 4
CHECK_PER_REPO = 12
WORDS_MIN = 300
NON_LATIN_MAX = 30
MARK = re.compile(r"claude", re.I)
POSTS = re.compile(r"(^|/)(_posts|content/posts?|content/blog|posts|blog)/[^/]+(/index)?\.(md|markdown|mdx)$")
NON_LATIN = re.compile(r"[\u3040-\u30ff\u4e00-\u9fff\uac00-\ud7af\u0400-\u04ff]")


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
    repos = []
    for query in QUERIES:
        for page in range(1, SEARCH_PAGES + 1):
            got = api(f"search/commits?q={urllib.parse.quote(query)}&sort=committer-date&order=desc"
                      f"&per_page=100&page={page}", pause=8)
            if not got or not got.get("items"):
                break
            for item in got["items"]:
                full = item["repository"]["full_name"]
                if full not in repos and not full.lower().endswith("/suikou"):
                    repos.append(full)
        print(f"{query}: 候補のリポジトリ {len(repos)} 件", file=sys.stderr, flush=True)
    rows = []
    for full in repos:
        info = api(f"repos/{full}")
        if not info or info.get("fork"):
            continue
        branch = info["default_branch"]
        tree = api(f"repos/{full}/git/trees/{urllib.parse.quote(branch)}?recursive=1")
        if not tree:
            continue
        paths = sorted(t["path"] for t in tree.get("tree", [])
                       if t["type"] == "blob" and POSTS.search(t["path"]) and t.get("size", 0) >= 1500)
        taken = 0
        for path in paths[:CHECK_PER_REPO]:
            if taken >= PER_REPO:
                break
            commits = api(f"repos/{full}/commits?path={urllib.parse.quote(path)}&per_page=100")
            if not commits or not all(MARK.search(c["commit"]["message"]) for c in commits):
                continue
            src = raw(full, branch, path)
            if not src or not acceptable(src):
                continue
            name = f"{full.replace('/', '__')}__{path.replace('/', '_')}"[:200]
            if not name.endswith(".md"):
                name += ".md"
            (out_dir / name).write_text(src, encoding="utf-8")
            rows.append((full, path, str(len(commits))))
            taken += 1
    with (out_dir / "provenance.tsv").open("w", encoding="utf-8") as f:
        f.write("repo\tpath\tcommits\n")
        for row in rows:
            f.write("\t".join(row) + "\n")
    print(f"確認したリポジトリ {len(repos)} 件、採用した文書 {len(rows)} 件、"
          f"リポジトリ {len({r[0] for r in rows})} 件")


if __name__ == "__main__":
    main(sys.argv[1:])
