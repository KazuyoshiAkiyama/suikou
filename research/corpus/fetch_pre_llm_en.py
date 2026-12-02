"""英語の README と Rust RFC を、LLM の普及より前の時点の内容で取得し直す。

`corpus/cache/readmes` と `corpus/cache/rfcs` は、取得した時点の内容である。内容が確定した時期を
確かめていないため、LLM の普及より後に書かれた文を含む可能性がある。このスクリプトは、同じ文書を
基準日 2022-11-30 より前の最後のコミットの時点で取得する。基準日より前にコミットが無い
リポジトリと、その時点で文書が無いものは対象から外れる。

- README: `corpus/cache/readmes` のファイル名（`言語__所有者__リポジトリ.md`）からリポジトリを読み、
  基準日より前のコミットのツリーから、直下の README を取得する。
- Rust RFC: `rust-lang/rfcs` を基準日より前のコミットへ戻して、`corpus/cache/rfcs` と同じ名前の
  ファイルを取得する。

出力は `<出力先>/readme_en` と `<出力先>/rfcs` に、元と同じファイル名で書く。
それぞれの provenance.tsv に、リポジトリ、経路、コミット、日付を記録する。取得した文書は再配布しない。

使い方: python3 -I fetch_pre_llm_en.py <出力先>
"""

import json
import pathlib
import re
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.parse
import urllib.request

CUTOFF = "2022-11-30"
READMES = pathlib.Path("corpus/cache/readmes")
RFCS = pathlib.Path("corpus/cache/rfcs")


def api(path):
    out = subprocess.run(["gh", "api", "-X", "GET", path], capture_output=True, text=True, check=False)
    time.sleep(0.3)
    if out.returncode != 0:
        return None
    try:
        return json.loads(out.stdout)
    except json.JSONDecodeError:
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


def readmes(out_dir):
    out_dir.mkdir(parents=True, exist_ok=True)
    rows = []
    seen = no_commit = no_file = 0
    for p in sorted(READMES.glob("*.md")):
        parts = p.stem.split("__")
        if len(parts) != 3:
            continue
        seen += 1
        full = f"{parts[1]}/{parts[2]}"
        commits = api(f"repos/{full}/commits?per_page=1&until={CUTOFF}T00:00:00Z")
        if not commits:
            no_commit += 1
            continue
        sha = commits[0]["sha"]
        date = commits[0]["commit"]["committer"]["date"]
        tree = api(f"repos/{full}/git/trees/{sha}")
        names = [t["path"] for t in (tree or {}).get("tree", [])
                 if t["type"] == "blob" and re.fullmatch(r"readme(\.md|\.markdown)?", t["path"], flags=re.I)]
        src = raw(full, sha, names[0]) if names else None
        if not src or len(src) < 400:
            no_file += 1
            continue
        (out_dir / p.name).write_text(src, encoding="utf-8")
        rows.append((full, names[0], sha, date))
    with (out_dir / "provenance.tsv").open("w", encoding="utf-8") as f:
        f.write("repo\tpath\tsha\tdate\n")
        for row in rows:
            f.write("\t".join(row) + "\n")
    print(f"README: 確認 {seen} 件、採用 {len(rows)} 件、基準日より前のコミットが無い {no_commit} 件、"
          f"README が無いか短い {no_file} 件")


def rfcs(out_dir):
    out_dir.mkdir(parents=True, exist_ok=True)
    rows = []
    with tempfile.TemporaryDirectory() as tmp:
        def git(*args):
            return subprocess.run(["git", *args], cwd=tmp, capture_output=True, text=True, check=False)
        subprocess.run(["git", "clone", "--quiet", "--filter=blob:none", "--no-checkout",
                        "https://github.com/rust-lang/rfcs.git", tmp], check=True)
        sha = git("rev-list", "-1", f"--before={CUTOFF}", "HEAD").stdout.strip()
        date = git("show", "-s", "--format=%cI", sha).stdout.strip()
        git("checkout", "--quiet", sha)
        seen = 0
        for p in sorted(RFCS.glob("*.md")):
            seen += 1
            rel = p.name.replace("__", "/", 1)
            src_path = pathlib.Path(tmp) / rel
            if not src_path.exists():
                continue
            (out_dir / p.name).write_text(src_path.read_text(encoding="utf-8", errors="replace"), encoding="utf-8")
            rows.append(("rust-lang/rfcs", rel, sha, date))
    with (out_dir / "provenance.tsv").open("w", encoding="utf-8") as f:
        f.write("repo\tpath\tsha\tdate\n")
        for row in rows:
            f.write("\t".join(row) + "\n")
    print(f"Rust RFC: 確認 {seen} 件、採用 {len(rows)} 件（{date[:10]} の時点）")


def main(argv):
    out = pathlib.Path(argv[0])
    rfcs(out / "rfcs")
    readmes(out / "readme_en")


if __name__ == "__main__":
    main(sys.argv[1:])
