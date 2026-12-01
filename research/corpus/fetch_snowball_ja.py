"""日本語で書き下ろされた技術文書を、既知の著者と組織のリポジトリから広く集める。

fetch_native_ja.py は13件のリポジトリを固定で取る。このスクリプトは、所有者を起点にして
その所有者のリポジトリを一覧し、基準日 2022-11-30 より前の最後のコミットの時点で
日本語の Markdown を取得する。基準日より前の内容だけを取るため、LLM の普及より後に
書かれた文は入らない。

所有者は次の2種類である。

- fetch_native_ja.py と fetch_pre_llm_ja.py が日本語の文書を取得できたリポジトリの所有者
- 日本に拠点を置き、日本語の文書を公開している組織（OWNERS の後半）

翻訳を除外するため、フォークと、名前か説明に翻訳を示す語があるリポジトリは対象にしない。
1つの所有者から取るリポジトリはスターの多い順に REPOS_PER_OWNER 件まで、
1つのリポジトリから取る文書は PER_REPO 件までとする。

文書は経路から次の種別に分けて、種別ごとのディレクトリへ書く。

- decision: 経路に adr か decision を含む
- design: 経路に design、rfc、proposal、architecture のいずれかを含む
- readme: リポジトリの直下の README
- docs: それ以外

provenance.tsv に、リポジトリ、経路、コミット、日付、許諾、種別を記録する。
取得した文書は再配布しない。

使い方: python3 -I fetch_snowball_ja.py <出力先>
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
OWNERS = [
    # 既存のコーパスで日本語の文書を取得できた所有者
    "kaityo256", "future-architect", "asciidwango", "azu", "dwango", "hatena", "mixi-inc",
    "cookpad", "sacloud", "Fintan-contents", "ugdark", "igapyon", "1ft-seabass", "yutkat",
    "shoya140", "changeworld", "gloryof", "y-meguro", "tis-abe-akira", "ut-issl", "opap-jp",
    # 日本に拠点を置き、日本語の文書を公開している組織
    "cybozu", "cybozu-go", "mercari", "pixiv", "line", "DeNA", "kufu", "freee", "digital-go-jp",
    "voyagegroup", "CyberAgent", "yahoojapan", "classmethod", "moneyforward", "recruit-tech",
    "nttcom", "gree", "kayac", "pepabo", "wantedly", "shiguredo", "textlint-ja", "rurema",
    "rubima", "jser", "efcl", "nulab", "smarthr", "ipa-digital", "SmartHR", "lapras-inc",
    "retrieva", "pfnet", "pfnet-research", "ueokande", "Shinpeim", "t-wada", "progit",
    "increments", "oreilly-japan", "TechBooster", "vvakame", "kmuto", "takahashim",
]
REPOS_PER_OWNER = 40
PER_REPO = 30
DOC_MIN = 400
PROSE_MIN = 200
KANA_MIN = 300
HAN_KANA_RATIO = 10
SKIP_WORDS = ["template", "changelog", "license", "code_of_conduct", "node_modules", "vendor/",
              "summary.md", ".github/", "third_party", "contributing"]
TRANSLATED = re.compile(r"翻訳|和訳|日本語訳|邦訳|translat|l10n|i18n|[-_.]ja$|[-_]jp$|^ja[-_.]", re.I)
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


def repos_of(owner):
    found = []
    for page in range(1, 6):
        got = api(f"users/{owner}/repos?per_page=100&page={page}&type=owner")
        if not got:
            break
        found.extend(got)
        if len(got) < 100:
            break
    keep = []
    for r in found:
        if r.get("fork") or (r.get("created_at") or "9999") >= CUTOFF:
            continue
        if TRANSLATED.search(r["name"]) or TRANSLATED.search(r.get("description") or ""):
            continue
        keep.append(r)
    keep.sort(key=lambda r: -r.get("stargazers_count", 0))
    return keep[:REPOS_PER_OWNER]


def acceptable(src):
    kana = len(KANA.findall(src))
    han = len(HAN.findall(src))
    prose = len(re.sub(r"\s", "", re.sub(r"```.*?```", "", src, flags=re.S)))
    return len(src) >= DOC_MIN and prose >= PROSE_MIN and kana >= KANA_MIN and han <= kana * HAN_KANA_RATIO


def kind_of(path):
    low = path.lower()
    if re.search(r"(^|/)(adrs?|decisions?)(/|[-_.])|architecture[-_ ]decision", low):
        return "decision"
    if re.search(r"design|(^|/)rfcs?(/|[-_.])|proposal|architecture", low):
        return "design"
    if re.fullmatch(r"readme(\.ja|_ja|-ja)?\.md", low):
        return "readme"
    return "docs"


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
    rows = []
    for owner in OWNERS:
        repos = repos_of(owner)
        got_owner = 0
        for r in repos:
            full = r["full_name"]
            commits = api(f"repos/{full}/commits?per_page=1&until={CUTOFF}T00:00:00Z")
            if not commits:
                continue
            sha = commits[0]["sha"]
            date = commits[0]["commit"]["committer"]["date"]
            tree = api(f"repos/{full}/git/trees/{sha}?recursive=1")
            if not tree:
                continue
            paths = sorted(t["path"] for t in tree.get("tree", [])
                           if t["type"] == "blob" and t["path"].lower().endswith(".md")
                           and t.get("size", 0) >= DOC_MIN
                           and not any(w in t["path"].lower() for w in SKIP_WORDS))
            # 種別のある文書を先に確保して、残りの枠を docs へ等間隔に割り当てる。
            typed = [p for p in paths if kind_of(p) != "docs"]
            rest = [p for p in paths if kind_of(p) == "docs"]
            room = max(0, PER_REPO - min(len(typed), PER_REPO))
            step = max(1, -(-len(rest) // room)) if room else 1
            wanted = typed[:PER_REPO] + (rest[::step][:room] if room else [])
            license_id = (r.get("license") or {}).get("spdx_id") or "NONE"
            for path in wanted:
                src = raw(full, sha, path)
                if src is None or not acceptable(src):
                    continue
                kind = kind_of(path)
                dest = out_dir / kind
                dest.mkdir(parents=True, exist_ok=True)
                name = f"{full.replace('/', '__')}__{path.replace('/', '_')}"[:200]
                if not name.endswith(".md"):
                    name += ".md"
                (dest / name).write_text(src, encoding="utf-8")
                rows.append((full, path, sha, date, license_id, kind))
                got_owner += 1
        print(f"{owner}: リポジトリ {len(repos)} 件、採用した文書 {got_owner} 件", file=sys.stderr, flush=True)
    out_dir.mkdir(parents=True, exist_ok=True)
    with (out_dir / "provenance.tsv").open("w", encoding="utf-8") as f:
        f.write("repo\tpath\tsha\tdate\tlicense\tkind\n")
        for row in rows:
            f.write("\t".join(row) + "\n")
    kinds = {}
    for row in rows:
        kinds[row[5]] = kinds.get(row[5], 0) + 1
    print(f"採用した文書 {len(rows)} 件 {kinds}、リポジトリ {len({r[0] for r in rows})} 件")


if __name__ == "__main__":
    main(sys.argv[1:])
