"""演習で書いた文書を検査して、結果を results.tsv に追記する。

組み込みのプロファイルで検査する。リポジトリの `.suikou/profile.toml` はこのリポジトリの文書の
ための上書きであり、演習の文書には当てない。そのため、実行のディレクトリを作業ディレクトリにして
`suikou check` を実行する。ドキュメントタイプは、文書のフロントマターから読まれる。

追記する列は、実行の名前、条件、稿の番号、文書、error と warning の件数、発火した規則と指標である。

使い方:
  python3 -I research/exercise/score.py <実行のディレクトリ> <実行の名前> <条件> <稿の番号>
"""

import json
import pathlib
import subprocess
import sys


def main(argv):
    run_dir, name, condition, draft = pathlib.Path(argv[0]).resolve(), argv[1], argv[2], argv[3]
    root = pathlib.Path(__file__).resolve().parents[2]
    binary = root / "target/release/suikou"
    results = root / "research/exercise/results.tsv"
    if not results.exists():
        results.write_text("run\tcondition\tdraft\tdoc\tfindings\tfired\n", encoding="utf-8")
    total = 0
    with results.open("a", encoding="utf-8") as out:
        for doc in sorted(run_dir.glob("*.md")):
            report = subprocess.run([str(binary), "check", doc.name, "--lang", "ja", "--format", "json"],
                                    capture_output=True, text=True, cwd=run_dir).stdout
            fired = []
            count = 0
            for rep in json.loads(report).values():
                for m in rep["document"]:
                    if m["severity"] in ("warning", "error"):
                        fired.append(m["metric"])
                        count += 1
                for x in rep["local"]:
                    if x["severity"] in ("warning", "error"):
                        fired.append(f"{x['rule_id']}×{len(x['positions'])}")
                        count += len(x["positions"])
            total += count
            out.write("\t".join([name, condition, draft, doc.name, str(count), " ".join(fired) or "-"]) + "\n")
            print(f"{doc.name}: {count} 件 {' '.join(fired)}")
    print(f"合計 {total} 件")


if __name__ == "__main__":
    main(sys.argv[1:])
