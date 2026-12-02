"""LLM の普及より前に書かれたと確認できる、日本語の決定の記録と設計文書を集める。

D-44 は、GitHub から集めた日本語の文書を較正に使わないと決めた。AI が書いた文書の混入を
否定できないためである。このスクリプトは、その確認の手段をコミットの日付に置く。
候補のファイルごとに、基準日より前の最後のコミットを探し、その時点の内容を取得する。
基準日より前のコミットが無いファイルは採用しない。

基準日は 2022-11-30 とする。ChatGPT が公開された日であり、これより前の文書に
対話型の LLM が書いた文章が混ざる可能性は低い。作者の日付とコミッターの日付の両方が
基準日より前であることを確認する。

候補はコード検索で集める。決定の記録は `adr` や `decisions` を経路に持つファイル、
設計文書は `design` や `rfcs` を経路に持つファイルを対象にする。定義済みの節を2つ以上持つ
手順書と、入口の文書と、設計文書に特有の節を持つ文書も同じ方法で集める。種類の名前が `_en` で終わるものは英語の文書である。

文書の条件は fetch_ai_docs_ja.py と同じにする。
- 仮名が 300 字以上あること。漢字が仮名の 10 倍を超えるものは中国語とみなして除く。
- 全体で 400 字以上、コードブロックを除いた地の文が 200 字以上あること。
- ファイル名に template、changelog、license を含むものは除く。

1 リポジトリから取る数は 4 件まで、1 所有者から取る数は 8 件までとする。
上限が無いと、1つのプロジェクトの書き方を人間の書き方と取り違える。

出力は `<出力先>/<種類>/<所有者>__<リポジトリ>__<経路の / を _ に置換>` の名前で書く。
同じディレクトリの provenance.tsv に、リポジトリ、経路、コミット、日付、許諾を記録する。
取得した文書は再配布しない。

使い方: python3 -I fetch_pre_llm_ja.py <出力先> [adr|adr_commits|design|design_sections_ja|design_sections_en|howto_sections_ja|howto_sections_en|overview_ja|overview_en ...]
"""

import base64
import collections
import json
import pathlib
import re
import subprocess
import sys
import time
import urllib.parse

CUTOFF = "2022-11-30T00:00:00Z"
QUERIES = {
    "adr": [
        '"ステータス" "決定" path:adr extension:md',
        '"コンテキスト" "決定" path:adr extension:md',
        '"背景" "決定" path:adr extension:md',
        '"決定" "結果" path:adr extension:md',
        '"背景" "決定" path:decisions extension:md',
        '"採用" "理由" path:adr extension:md',
        '"決定" path:architecture-decision extension:md',
        '"決定事項" "理由" path:docs extension:md',
    ],
    "design": [
        '"背景" "設計" path:design extension:md',
        '"目的" "設計" path:design-doc extension:md',
        '"設計方針" path:docs extension:md',
        '"背景" "提案" path:rfcs extension:md',
        '"モチベーション" "提案" path:rfcs extension:md',
        '"概要" "設計" path:docs/design extension:md',
        '"基本設計" path:docs extension:md',
        '"背景" "代替案" extension:md',
        '"方式設計" extension:md',
        '"設計書" "目的" path:doc extension:md',
    ],
    # 設計文書に特有の節を持つ文書。経路ではなく見出しで探す。設計文書の書き方の例を取り出すために集める。
    # `design` の検索は経路に頼るため、日記や法令のように設計文書でない文書が混ざった。
    "design_sections_ja": [
        '"## 設計方針" extension:md',
        '"## 代替案" extension:md',
        '"## 詳細設計" extension:md',
        '"## 概要設計" extension:md',
        '"## 内部設計" extension:md',
        '"## 設計思想" extension:md',
        '"## 設計判断" extension:md',
        '"## 非機能要件" "## 設計" extension:md',
        '"## アーキテクチャ" "## 設計" extension:md',
        '"## ゴール" "## 非ゴール" extension:md',
        '"## 背景" "## 設計" extension:md',
        '"## 背景" "## 提案" extension:md',
        '"## 課題" "## 方針" extension:md',
        '"## 要件" "## 設計" extension:md',
        '"## データ構造" "## 処理" extension:md',
        '"## モジュール構成" extension:md',
        '"## 処理概要" extension:md',
        '"## 制約" "## 方針" extension:md',
        '"## 検討事項" "設計" extension:md',
        '"Design Doc" "## 背景" extension:md',
    ],
    "design_sections_en": [
        '"## Goals" "## Non-Goals" "## Design" extension:md',
        '"## Motivation" "## Alternatives considered" extension:md',
        '"## Background" "## Proposal" "## Alternatives" extension:md',
        '"## Detailed design" "## Drawbacks" extension:md',
        '"## Design" "## Alternatives Considered" extension:md',
        '"## Proposed design" extension:md',
        '"## Design overview" "## Motivation" extension:md',
        '"## Problem statement" "## Proposed solution" extension:md',
        '"## Rationale" "## Design" "## Motivation" extension:md',
        '"## Non-goals" "## Proposal" extension:md',
    ],
    # 定義済みの節を2つ以上持つ手順書。節の順序の規則を計測するために集める。
    "howto_sections_ja": [
        '"## 前提条件" "## 手順" extension:md',
        '"## 前提" "## 確認" extension:md',
        '"## 事前準備" "## 手順" extension:md',
        '"## 前提条件" "## 確認" extension:md',
        '"## 用意するもの" "## 手順" extension:md',
    ],
    "howto_sections_en": [
        '"## Prerequisites" "## Verify" extension:md',
        '"## Prerequisites" "## Steps" extension:md',
        '"## Prerequisites" "## Procedure" extension:md',
        '"## Prerequisites" "## Verification" extension:md',
        '"## Before you begin" "## Steps" extension:md',
        '"## Before you begin" "## Verify" extension:md',
    ],
    # 入口の文書。必須の節を外部の文書で検証するために集める。
    "overview_ja": [
        '"とは" filename:overview.md',
        '"とは" filename:introduction.md',
        '"概要" filename:overview.md path:docs',
        '"はじめに" filename:introduction.md path:docs',
        '"とは" filename:about.md path:docs',
    ],
    "overview_en": [
        '"is a" filename:overview.md path:docs',
        '"is a" filename:introduction.md path:docs',
        '"is an" filename:overview.md path:docs',
        '"What is" filename:introduction.md path:docs',
        '"is a" filename:what-is.md',
        '"is a" filename:about.md path:docs',
    ],
}
# 日本語の決定の記録は、コード検索では基準日より前のものが見つからなかった（842 件中 0 件）。
# コミット検索は日付で絞り込めるため、基準日より前に決定の記録を追加したコミットから
# リポジトリを探し、その時点のツリーから決定の記録を取り出す。
COMMIT_QUERIES = [
    "ADR 追加", "ADR 作成", "ADR 更新", "ADRを", "adr 決定", "ADR 記録",
    "アーキテクチャ決定", "意思決定記録", "設計判断 記録", "Architecture Decision Record 追加",
    "決定記録", "ADR 書く", "adr 日本語",
]
ADR_PATH = re.compile(r"(^|/)(adrs?|decisions?|architecture[-_]decisions?[-_a-z]*)/[^/]+\.md$", re.I)
COMMIT_SLEEP = 8
SEARCH_PAGES = 3
CODE_SLEEP = 7
API_SLEEP = 1.0
RATE_SLEEP = 60
RATE_RETRY = 10
PER_REPO = 4
PER_OWNER = 8
TOTAL_MAX = 250
DOC_MIN = 400
PROSE_MIN = 200
KANA_MIN = 300
HAN_KANA_RATIO = 10
SKIP_WORDS = ["template", "changelog", "license", "code_of_conduct", "node_modules", "readme"]

KANA = re.compile(r"[぀-ヿ]")
HAN = re.compile(r"[一-鿿]")


def gh(path, sleep):
    """gh api を呼ぶ。制限に当たった場合は待ってから同じ呼び出しを繰り返す。"""
    time.sleep(sleep)
    for _ in range(RATE_RETRY + 1):
        out = subprocess.run(["gh", "api", "-X", "GET", path], capture_output=True, text=True, check=False)
        if out.returncode == 0:
            try:
                return json.loads(out.stdout)
            except json.JSONDecodeError:
                return None
        err = (out.stderr + out.stdout).lower()
        if "rate limit" in err or "abuse" in err:
            print(f"制限に当たった。{RATE_SLEEP} 秒待つ", file=sys.stderr)
            time.sleep(RATE_SLEEP)
            continue
        return None
    return None


def candidates(kind):
    """コード検索で候補を集める。戻り値は (リポジトリ, 経路) の一覧。"""
    seen, out = set(), []
    for query in QUERIES[kind]:
        for page in range(1, SEARCH_PAGES + 1):
            q = urllib.parse.quote(query)
            res = gh(f"search/code?q={q}&per_page=100&page={page}", CODE_SLEEP)
            if not isinstance(res, dict) or not res.get("items"):
                break
            for item in res["items"]:
                key = (item["repository"]["full_name"], item["path"])
                low = item["path"].lower()
                if key in seen or any(w in low for w in SKIP_WORDS):
                    continue
                seen.add(key)
                out.append(key)
            print(f"{kind} {query} p{page}: 候補 {len(out)} 件", file=sys.stderr)
    return out


def before_cutoff(full, path):
    """基準日より前の最後のコミットを返す。無い場合は None。"""
    q = urllib.parse.quote(path)
    commits = gh(f"repos/{full}/commits?path={q}&until={CUTOFF}&per_page=1", API_SLEEP)
    if not isinstance(commits, list) or not commits:
        return None
    c = commits[0]
    author = c["commit"]["author"]["date"]
    committer = c["commit"]["committer"]["date"]
    if max(author, committer) >= CUTOFF:
        return None
    return c["sha"], max(author, committer)


def content_at(full, path, sha):
    q = urllib.parse.quote(path)
    res = gh(f"repos/{full}/contents/{q}?ref={sha}", API_SLEEP)
    if not isinstance(res, dict) or res.get("encoding") != "base64":
        return None
    try:
        return base64.b64decode(res["content"]).decode("utf-8")
    except (ValueError, UnicodeDecodeError):
        return None


DESIGN_HEADING_JA = re.compile(r"設計|方針|代替案|背景|目的|要件|仕様|アーキテクチャ|構成|課題|検討|ゴール|制約|前提|提案|概要|処理|データ構造|インターフェース")
DESIGN_HEADING_EN = re.compile(r"design|motivation|goal|alternative|background|proposal|rationale|drawback|overview|problem|solution|requirement|architecture", re.I)
DESIGN_HEADINGS_MIN = 3


def design_headings(src, pattern):
    body = re.sub(r"```.*?```", "", src, flags=re.S)
    return sum(1 for h in re.findall(r"^#{1,4}\s+(.+)$", body, flags=re.M) if pattern.search(h))


def acceptable(src, kind):
    # 設計文書に特有の節が少ない文書は、設計文書ではない。
    if kind == "design_sections_ja" and design_headings(src, DESIGN_HEADING_JA) < DESIGN_HEADINGS_MIN:
        return False
    if kind == "design_sections_en" and design_headings(src, DESIGN_HEADING_EN) < DESIGN_HEADINGS_MIN:
        return False
    kana = len(KANA.findall(src))
    han = len(HAN.findall(src))
    prose = len(re.sub(r"\s", "", re.sub(r"```.*?```", "", src, flags=re.S)))
    if len(src) < DOC_MIN or prose < PROSE_MIN:
        return False
    if kind.endswith("_en"):
        # 英語の文書。仮名と漢字をほとんど含まず、単語が 150 以上あること。
        return kana + han <= 20 and len(src.split()) >= 150
    return kana >= KANA_MIN and han <= kana * HAN_KANA_RATIO


def collect(kind, out_root):
    out_dir = out_root / kind
    out_dir.mkdir(parents=True, exist_ok=True)
    per_repo, per_owner = collections.Counter(), collections.Counter()
    licenses, rows = {}, []
    stats = collections.Counter()
    for full, path in candidates(kind):
        if len(rows) >= TOTAL_MAX:
            break
        owner = full.split("/")[0]
        if per_repo[full] >= PER_REPO or per_owner[owner] >= PER_OWNER:
            stats["cap"] += 1
            continue
        found = before_cutoff(full, path)
        if not found:
            stats["after_cutoff"] += 1
            continue
        sha, date = found
        src = content_at(full, path, sha)
        if src is None:
            stats["no_content"] += 1
            continue
        if not acceptable(src, kind):
            stats["not_japanese_prose"] += 1
            continue
        if full not in licenses:
            repo = gh(f"repos/{full}", API_SLEEP)
            lic = (repo or {}).get("license") or {}
            licenses[full] = lic.get("spdx_id") or "NONE"
        name = f"{full.replace('/', '__')}__{path.replace('/', '_')}"
        (out_dir / name).write_text(src, encoding="utf-8")
        per_repo[full] += 1
        per_owner[owner] += 1
        rows.append((full, path, sha, date, licenses[full]))
        print(f"{kind}: 採用 {len(rows)} 件 {full} {path} {date[:10]}", file=sys.stderr)
    with (out_dir / "provenance.tsv").open("w", encoding="utf-8") as f:
        f.write("repo\tpath\tsha\tdate\tlicense\n")
        for row in rows:
            f.write("\t".join(row) + "\n")
    print(f"{kind}: 採用 {len(rows)} 件、除外 {dict(stats)}")


def collect_adr_by_commits(out_root):
    """コミット検索で見つけたリポジトリから、基準日より前の決定の記録を取り出す。"""
    kind = "adr_commits"
    out_dir = out_root / kind
    out_dir.mkdir(parents=True, exist_ok=True)
    repos = []
    for query in COMMIT_QUERIES:
        for page in range(1, SEARCH_PAGES + 1):
            q = urllib.parse.quote(f"{query} committer-date:<{CUTOFF[:10]}")
            res = gh(f"search/commits?q={q}&per_page=100&page={page}", COMMIT_SLEEP)
            if not isinstance(res, dict) or not res.get("items"):
                break
            for item in res["items"]:
                full = item["repository"]["full_name"]
                if full not in repos:
                    repos.append(full)
            print(f"{kind} {query} p{page}: リポジトリ {len(repos)} 件", file=sys.stderr)
            if len(res["items"]) < 100:
                break
    per_owner, rows, stats = collections.Counter(), [], collections.Counter()
    for full in repos:
        owner = full.split("/")[0]
        if per_owner[owner] >= PER_OWNER:
            stats["cap"] += 1
            continue
        commits = gh(f"repos/{full}/commits?until={CUTOFF}&per_page=1", API_SLEEP)
        if not isinstance(commits, list) or not commits:
            stats["after_cutoff"] += 1
            continue
        sha = commits[0]["sha"]
        date = max(commits[0]["commit"]["author"]["date"], commits[0]["commit"]["committer"]["date"])
        if date >= CUTOFF:
            stats["after_cutoff"] += 1
            continue
        tree = gh(f"repos/{full}/git/trees/{sha}?recursive=1", API_SLEEP)
        paths = [t["path"] for t in (tree or {}).get("tree", [])
                 if t.get("type") == "blob" and ADR_PATH.search(t["path"])
                 and not any(w in t["path"].lower() for w in SKIP_WORDS)]
        if not paths:
            stats["no_adr_path"] += 1
            continue
        repo = gh(f"repos/{full}", API_SLEEP)
        lic = ((repo or {}).get("license") or {}).get("spdx_id") or "NONE"
        taken = 0
        for path in sorted(paths):
            if taken >= PER_REPO:
                break
            src = content_at(full, path, sha)
            if src is None or not acceptable(src, kind):
                stats["not_japanese_prose"] += 1
                continue
            name = f"{full.replace('/', '__')}__{path.replace('/', '_')}"
            (out_dir / name).write_text(src, encoding="utf-8")
            rows.append((full, path, sha, date, lic))
            taken += 1
            print(f"{kind}: 採用 {len(rows)} 件 {full} {path} {date[:10]}", file=sys.stderr)
        per_owner[owner] += taken
    with (out_dir / "provenance.tsv").open("w", encoding="utf-8") as f:
        f.write("repo\tpath\tsha\tdate\tlicense\n")
        for row in rows:
            f.write("\t".join(row) + "\n")
    print(f"{kind}: リポジトリ {len(repos)} 件、採用 {len(rows)} 件、除外 {dict(stats)}")


def main(argv):
    out_root = pathlib.Path(argv[0])
    for kind in argv[1:] or list(QUERIES):
        if kind == "adr_commits":
            collect_adr_by_commits(out_root)
        else:
            collect(kind, out_root)


if __name__ == "__main__":
    main(sys.argv[1:])
