"""日本語で書き下ろされた技術文書を、LLM の普及より前の時点で集める。

参照コーパスの日本語（`corpus/cache/pro_ja`）は、すべて翻訳である。書き下ろしの文書で
指標の分布を確認するために、既知のリポジトリを基準日より前のコミットへ戻して取得する。
基準日は fetch_pre_llm_ja.py と同じ 2022-11-30 とする。

対象は、研修の教材、解説書、コーディング規約のように、人が日本語で書いたことが
リポジトリの性質から分かるものに限る。コード検索で見つけたリポジトリは使わない。

文書の条件は fetch_pre_llm_ja.py と同じにする。1 リポジトリから取る数は 40 件までとし、
経路の順に等間隔で選ぶ。上限が無いと、1つの教材の書き方が全体を支配する。

出力は `<出力先>/<所有者>__<リポジトリ>__<経路の / を _ に置換>` の名前で書く。
provenance.tsv に、リポジトリ、コミット、日付、許諾、採用した数を記録する。
取得した文書は再配布しない。

使い方: python3 -I fetch_native_ja.py <出力先>
"""

import json
import pathlib
import re
import subprocess
import sys
import tempfile

CUTOFF = "2022-11-30"
REPOS = [
    "kaityo256/sevendayshpc",
    "kaityo256/python_zero",
    "kaityo256/github",
    "future-architect/coding-standards",
    "asciidwango/js-primer",
    "azu/JavaScript-Plugin-Architecture",
    "azu/promises-book",
    "dwango/scala_text",
    "hatena/Hatena-Textbook",
    "mixi-inc/iOSTraining",
    "mixi-inc/AndroidTraining",
    "mixi-inc/JavaScriptTraining",
    "cookpad/styleguide",
]
PER_REPO = 40
DOC_MIN = 400
PROSE_MIN = 200
KANA_MIN = 300
HAN_KANA_RATIO = 10
SKIP_WORDS = ["template", "changelog", "license", "code_of_conduct", "node_modules", "summary.md"]
KANA = re.compile(r"[぀-ヿ]")
HAN = re.compile(r"[一-鿿]")


def git(args, cwd=None):
    return subprocess.run(["git", *args], cwd=cwd, capture_output=True, text=True, check=False)


def acceptable(src):
    kana = len(KANA.findall(src))
    han = len(HAN.findall(src))
    prose = len(re.sub(r"\s", "", re.sub(r"```.*?```", "", src, flags=re.S)))
    return len(src) >= DOC_MIN and prose >= PROSE_MIN and kana >= KANA_MIN and han <= kana * HAN_KANA_RATIO


def license_of(full):
    out = subprocess.run(["gh", "api", "-X", "GET", f"repos/{full}"], capture_output=True, text=True, check=False)
    try:
        return (json.loads(out.stdout).get("license") or {}).get("spdx_id") or "NONE"
    except json.JSONDecodeError:
        return "UNKNOWN"


def main(argv):
    out_dir = pathlib.Path(argv[0])
    out_dir.mkdir(parents=True, exist_ok=True)
    rows = []
    for full in REPOS:
        with tempfile.TemporaryDirectory() as tmp:
            if git(["clone", "--quiet", "--filter=blob:none", "--no-checkout",
                    f"https://github.com/{full}.git", tmp]).returncode != 0:
                print(f"{full}: 取得できない", file=sys.stderr)
                continue
            rev = git(["rev-list", "-1", f"--before={CUTOFF}", "HEAD"], tmp).stdout.strip()
            if not rev:
                print(f"{full}: 基準日より前のコミットが無い", file=sys.stderr)
                continue
            date = git(["show", "-s", "--format=%cI", rev], tmp).stdout.strip()
            git(["checkout", "--quiet", rev], tmp)
            root = pathlib.Path(tmp)
            good = []
            for p in sorted(root.rglob("*.md")):
                rel = p.relative_to(root).as_posix()
                if rel.startswith(".git/") or any(w in rel.lower() for w in SKIP_WORDS):
                    continue
                try:
                    src = p.read_text(encoding="utf-8")
                except (UnicodeDecodeError, OSError):
                    continue
                if acceptable(src):
                    good.append((rel, src))
            step = max(1, -(-len(good) // PER_REPO))
            picked = good[::step][:PER_REPO]
            for rel, src in picked:
                name = f"{full.replace('/', '__')}__{rel.replace('/', '_')}"
                (out_dir / name).write_text(src, encoding="utf-8")
            if picked:
                rows.append((full, rev, date, license_of(full), str(len(picked))))
            print(f"{full}: {date[:10]} 条件を満たす文書 {len(good)} 件、採用 {len(picked)} 件", file=sys.stderr)
    with (out_dir / "provenance.tsv").open("w", encoding="utf-8") as f:
        f.write("repo\tsha\tdate\tlicense\tfiles\n")
        for row in rows:
            f.write("\t".join(row) + "\n")
    print(f"採用したリポジトリ {len(rows)} 件、文書 {sum(int(r[4]) for r in rows)} 件")


if __name__ == "__main__":
    main(sys.argv[1:])
