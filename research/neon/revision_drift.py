"""neon の書き直し（7d07fc5）以降の改稿で、文体がどう変化したかをコミットごとに測る。

特徴の定義は measure_pair.py と共有する。内容の追加と文体の変化は分離できないため、
値は改稿の影響の証明ではなく、後退が起きた時点を探す手掛かりとして読む。

使い方: python3 research/neon/revision_drift.py
"""
import subprocess
from concurrent.futures import ProcessPoolExecutor

from measure_pair import COMMIT, features, show

FILES = [f"docs/content/ja/{name}.md" for name in ("design", "development", "metrics", "tuning", "writing")]
KEYS = ["文長の中央（字）", "20字以下の文%", "和語の動詞/(和語の動詞+サ変)%", "否定で終わる文%"]


def commits(path):
    out = subprocess.run(["git", "log", "--reverse", "--format=%h %ad", "--date=short", f"{COMMIT}^..HEAD", "--", path],
                         capture_output=True, text=True, check=True).stdout
    return [line.split() for line in out.splitlines()]


def row(job):
    path, commit, date = job
    r = features(show(commit, path))
    return path, commit, date, r and [r[k] for k in KEYS]


def main():
    jobs = [(path, *c) for path in FILES for c in commits(path)]
    print("| 文書 | コミット | 日付 | " + " | ".join(KEYS) + " |\n|---|---|---|" + "---|" * len(KEYS))
    with ProcessPoolExecutor() as pool:
        for path, commit, date, values in pool.map(row, jobs):
            if values:
                print(f"| {path} | {commit} | {date} | " + " | ".join(f"{v:.1f}" for v in values) + " |")


if __name__ == "__main__":
    main()
