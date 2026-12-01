"""Zenn の記事から、日本語で書き下ろされた技術文書を集める。

Zenn の記事は、著者の GitHub リポジトリの `articles/` に Markdown で置かれる。
リポジトリの検索で名前に zenn を含むものを探し、基準日 2022-11-30 より前の最後のコミットの
時点の記事を取得する。基準日より前の内容だけを取るため、LLM の普及より後に書かれた文は入らない。

対象は、フロントマターが `type: "tech"` かつ `published: true` の記事に限る。
`type: "idea"` は技術の記事ではなく、公開していない記事は下書きである。
翻訳を除外するため、タイトルに翻訳を示す語がある記事は対象にしない。
1つのリポジトリから取る記事は PER_REPO 件までとし、経路の順に等間隔で選ぶ。

Qiita のストック数に当たる品質の手掛かりは、リポジトリからは得られない。
このコーパスは、Qiita で決めた値がほかの媒体でも成り立つかを確認するために使う。

出力は `<出力先>/<所有者>__<リポジトリ>__<ファイル名>` の名前で書く。provenance.tsv に、
リポジトリ、経路、コミット、日付を記録する。取得した文書は再配布しない。

使い方: python3 -I fetch_zenn_ja.py <出力先>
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
SEARCH_PAGES = 5
PER_REPO = 5
DOC_MIN = 400
PROSE_MIN = 200
KANA_MIN = 300
HAN_KANA_RATIO = 10
TRANSLATED = re.compile(r"翻訳|和訳|日本語訳|邦訳|訳して|translat", re.I)
KANA = re.compile(r"[぀-ヿ]")
HAN = re.compile(r"[一-鿿]")


def api(path):
    out = subprocess.run(["gh", "api", "-X", "GET", path], capture_output=True, text=True, check=False)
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


def published_tech(src):
    head = re.match(r"---\n(.*?)\n---\n", src, flags=re.S)
    if not head:
        return False
    front = head.group(1)
    if not re.search(r"^type:\s*[\"']?tech", front, flags=re.M):
        return False
    if not re.search(r"^published:\s*true", front, flags=re.M):
        return False
    title = re.search(r"^title:\s*(.*)$", front, flags=re.M)
    return not (title and TRANSLATED.search(title.group(1)))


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
    query = urllib.parse.quote(f"zenn in:name created:<{CUTOFF} fork:false")
    for page in range(1, SEARCH_PAGES + 1):
        got = api(f"search/repositories?q={query}&sort=stars&order=desc&per_page=100&page={page}")
        if not got or not got.get("items"):
            break
        repos.extend(r["full_name"] for r in got["items"])
        time.sleep(3)
    rows = []
    for full in repos:
        commits = api(f"repos/{full}/commits?per_page=1&until={CUTOFF}T00:00:00Z")
        if not commits:
            continue
        sha = commits[0]["sha"]
        date = commits[0]["commit"]["committer"]["date"]
        tree = api(f"repos/{full}/git/trees/{sha}?recursive=1")
        if not tree:
            continue
        paths = sorted(t["path"] for t in tree.get("tree", [])
                       if t["type"] == "blob" and re.fullmatch(r"articles/[^/]+\.md", t["path"])
                       and t.get("size", 0) >= DOC_MIN)
        good = []
        for path in paths:
            if len(good) >= PER_REPO * 3:
                break
            src = raw(full, sha, path)
            if src and published_tech(src) and acceptable(src):
                good.append((path, src))
        step = max(1, -(-len(good) // PER_REPO))
        for path, src in good[::step][:PER_REPO]:
            name = f"{full.replace('/', '__')}__{pathlib.Path(path).name}"
            (out_dir / name).write_text(src, encoding="utf-8")
            rows.append((full, path, sha, date))
    with (out_dir / "provenance.tsv").open("w", encoding="utf-8") as f:
        f.write("repo\tpath\tsha\tdate\n")
        for row in rows:
            f.write("\t".join(row) + "\n")
    print(f"確認したリポジトリ {len(repos)} 件、採用した文書 {len(rows)} 件、"
          f"リポジトリ {len({r[0] for r in rows})} 件")


if __name__ == "__main__":
    main(sys.argv[1:])
