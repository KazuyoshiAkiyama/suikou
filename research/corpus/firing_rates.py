"""コーパスごとに、規則と文書指標が発火する文書の割合を並べて出す。

組み込みのプロファイルで `suikou check` を実行し、warning か error の報告が1件以上ある
文書を「発火した文書」として数える。info は数えない。リポジトリの `.suikou/` の設定が
重ならないように、一時的なディレクトリを作業ディレクトリにして実行する。

`--doctype <タイプ>` を付けると、文書を一時的なディレクトリへ複製し、`.suikou/structure.toml` の
`[paths]` でそのドキュメントタイプを割り当ててから検査する。付けない場合は宣言の無い文書として検査する。

使い方:
  python3 research/corpus/firing_rates.py ja corpus/cache/native_ja corpus/cache/qiita_ja
  python3 research/corpus/firing_rates.py ja --doctype column corpus/cache/qiita_ja
"""
import collections
import json
import pathlib
import shutil
import subprocess
import sys
import tempfile


def rates(binary, lang, src, doctype):
    files = sorted(pathlib.Path(src).rglob("*.md"))
    fired = collections.Counter()
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        names = [str(p.resolve()) for p in files]
        if doctype:
            (root / "docs").mkdir()
            (root / ".suikou").mkdir()
            (root / ".suikou" / "structure.toml").write_text(
                f'[paths]\n"docs/" = "{doctype}"\n', encoding="utf-8")
            names = []
            for i, p in enumerate(files):
                shutil.copy(p, root / "docs" / f"{i:05d}.md")
                names.append(f"docs/{i:05d}.md")
        outputs = [subprocess.run([binary, "check", *names[i:i + 100], "--lang", lang, "--format", "json"],
                                  capture_output=True, text=True, cwd=root).stdout
                   for i in range(0, len(names), 100)]
    for out in outputs:
        for rep in json.loads(out).values():
            ids = {m["metric"] for m in rep["document"] if m["severity"] in ("warning", "error")}
            ids |= {x["rule_id"] for x in rep["local"] if x["severity"] in ("warning", "error")}
            fired.update(ids)
            if ids:
                fired["（1件以上の報告がある文書）"] += 1
    return len(files), fired


def main(argv):
    doctype = None
    if "--doctype" in argv:
        at = argv.index("--doctype")
        doctype = argv[at + 1]
        argv = argv[:at] + argv[at + 2:]
    lang, sources = argv[0], argv[1:]
    binary = str(pathlib.Path("target/release/suikou").resolve())
    results = [(pathlib.Path(s).name, *rates(binary, lang, s, doctype)) for s in sources]
    keys = sorted({k for _, _, fired in results for k in fired})
    print("| 規則または指標 | " + " | ".join(f"{name}（{n} 件）" for name, n, _ in results) + " |")
    print("|---|" + "---|" * len(results))
    for key in keys:
        cells = [f"{100 * fired[key] / n:.1f}%" if n else "-" for _, n, fired in results]
        print(f"| {key} | " + " | ".join(cells) + " |")


if __name__ == "__main__":
    main(sys.argv[1:])
