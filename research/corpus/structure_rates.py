"""コーパスにドキュメントタイプを割り当てて、構造の規則の発火率を数える。

一時的なディレクトリへ文書を複製し、`.suikou/structure.toml` の `[paths]` でドキュメントタイプを
割り当ててから `suikou check` を実行する。リポジトリの設定は重ならない。

ドキュメントタイプに `none` を指定すると、宣言の無い文書として検査する。

使い方:
  python3 research/corpus/structure_rates.py overview en corpus/cache/pre_llm/overview_en
"""
import collections
import json
import pathlib
import shutil
import subprocess
import sys
import tempfile


def main(argv):
    doctype, lang, src = argv[0], argv[1], pathlib.Path(argv[2])
    binary = str(pathlib.Path("target/release/suikou").resolve())
    files = sorted(p for p in src.rglob("*.md"))
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        (root / "docs").mkdir()
        (root / ".suikou").mkdir()
        if doctype != "none":
            (root / ".suikou" / "structure.toml").write_text(f'[paths]\n"docs/" = "{doctype}"\n', encoding="utf-8")
        for i, p in enumerate(files):
            shutil.copy(p, root / "docs" / f"{i:04d}.md")
        fired = collections.Counter()
        names = sorted(str(p.relative_to(root)) for p in (root / "docs").iterdir())
        for i in range(0, len(names), 100):
            out = subprocess.run([binary, "check", *names[i:i + 100], "--lang", lang, "--format", "json"],
                                 capture_output=True, text=True, cwd=root)
            for rep in json.loads(out.stdout).values():
                for rule in {x["rule_id"] for x in rep["local"] if x["rule_id"].startswith("structure/")}:
                    fired[rule] += 1
    print(f"{doctype} {lang} {src}: {len(files)} 文書")
    for rule, n in sorted(fired.items()):
        print(f"  {rule}: {n} 件（{100 * n / len(files):.1f}%）")


if __name__ == "__main__":
    main(sys.argv[1:])
