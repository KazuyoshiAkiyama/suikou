#!/usr/bin/env python3
"""文書ごとの文書指標の値の分布を、コーパスの出所ごとに出す。

閾値（コンマで区切って複数を指定できる）が、文書の単位で人間と AI を分けられる位置にあるかを確認する。
値を必ず出力させるため、閾値を極端な値にした一時的なプロファイルで `suikou check` を実行する。
下限を持つ指標は、下限より短い文書では値が出ない。リポジトリの `.suikou/profile.toml` が
重ならないように、一時的なディレクトリを作業ディレクトリにして実行する。

使い方:
  python3 research/shortdoc/metric_distribution.py ja.demonstrative_per_1k below 2.5,3.5,4.5 \\
      corpus/cache/pro_ja corpus/cache/ai_docs_ja
"""
import collections
import json
import pathlib
import statistics
import subprocess
import sys
import tempfile


def main(argv):
    metric, direction = argv[0], argv[1]
    thresholds = [float(t) for t in argv[2].split(",")]
    probe = 1e9 if direction == "below" else -1e9
    with tempfile.NamedTemporaryFile("w", suffix=".toml", delete=False) as f:
        f.write(f'name = "probe"\n[thresholds."{metric}"]\nvalue = {probe}\n'
                f'direction = "{direction}"\nseverity = "info"\nguidance = "probe"\n')
        profile = f.name
    print("| 出所 | 文書 | 第1四分位 | 中央 | 第3四分位 | " + " | ".join(f"{t:g} を外れる" for t in thresholds) + " |")
    print("|---|---|---|---|---|" + "---|" * len(thresholds))
    for d in argv[3:]:
        files = sorted(pathlib.Path(d).rglob("*.md"))
        groups = collections.defaultdict(list)
        for i in range(0, len(files), 100):
            chunk = [str(p.resolve()) for p in files[i:i + 100]]
            out = subprocess.run([str(pathlib.Path("target/release/suikou").resolve()), "check", *chunk,
                                  "--lang", metric.split(".")[0], "--format", "json", "--profile", profile],
                                 capture_output=True, text=True, cwd=tempfile.gettempdir()).stdout
            for name, rep in json.loads(out).items():
                for m in rep["document"]:
                    if m.get("metric") == metric:
                        base = pathlib.Path(name).name
                        source = base.split("__")[0] if "__" in base and d.endswith("pro_ja") else ""
                        groups[f"{pathlib.Path(d).name} {source}".strip()].append(m["value"])
        for label, vals in sorted(groups.items()):
            if len(vals) < 4:
                continue
            q = statistics.quantiles(vals, n=4)
            rates = []
            for t in thresholds:
                out_of = sum(1 for v in vals if (v < t if direction == "below" else v > t))
                rates.append(f"{100 * out_of / len(vals):.1f}%")
            print(f"| {label} | {len(vals)} | {q[0]:.2f} | {q[1]:.2f} | {q[2]:.2f} | " + " | ".join(rates) + " |")


if __name__ == "__main__":
    main(sys.argv[1:])
