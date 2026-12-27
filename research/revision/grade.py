"""run.py の出力を採点する。

- 移った表現: 会話の依頼にあり、最初の文書と要点だけの依頼には無い表現が、文書に出た数。
- 事実: 依頼した事実が最後の文書にある数。
- 検査: 最後の文書に対する suikou check --fail-on warning の終了コード。
- トークン: 入力、キャッシュの書き込み、キャッシュの読み込み、出力。

すべての手順を終えた実行だけを採点し、残りは失敗として数える。
--pairs を付けると、読み比べのための組を、条件の名前を伏せて作る。

使い方: python3 research/revision/grade.py <最初のフォルダ> <run.py の出力先> [--pairs <ディレクトリ>]
"""
import argparse
import json
import pathlib
import random
import re
import subprocess

from run import ARMS, DOC, ROOT, STEPS


def body(text):
    return re.sub(r"```.*?```", "", text, flags=re.S)


def leaked(text, steps=STEPS):
    return [w for s in steps for w in s["colloquial"] for _ in re.findall(w, body(text))]


def tokens(rows):
    keys = ("input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens", "output_tokens")
    return [sum(r["usage"][k] for r in rows) for k in keys]


def pairs(out, target, done):
    """条件の組ごとに、左右を入れ替えた2回分の組を作る。"""
    rng, key = random.Random(75), {}
    cells = [(a, b, t) for a, b in (("main", "fresh"), ("talk", "brief"), ("brief", "fresh"))
             for t in done[a] if t in done[b]]
    first = {c: rng.random() < 0.5 for c in cells}
    for reading in (1, 2):
        rng.shuffle(cells)
        for i, c in enumerate(cells, 1):
            a, b, t = c
            left, right = (a, b) if first[c] == (reading == 1) else (b, a)
            folder = target / f"r{reading}" / f"p{i}"
            folder.mkdir(parents=True)
            for side, arm in (("left", left), ("right", right)):
                (folder / f"{side}.md").write_text((out / f"{arm}-{t}-{len(STEPS)}.md").read_text())
            key[f"r{reading}/p{i}"] = {"left": left, "right": right, "trial": t}
    (target.parent / f"{target.name}-key.json").write_text(json.dumps(key))


def main():
    p = argparse.ArgumentParser()
    p.add_argument("first", type=pathlib.Path)
    p.add_argument("out", type=pathlib.Path)
    p.add_argument("--pairs", type=pathlib.Path)
    a = p.parse_args()
    clean = (a.first / DOC).read_text() + "".join(s["brief"] for s in STEPS)
    assert not leaked(clean), leaked(clean)
    folders = json.loads((a.out / "folders.json").read_text())
    done, failed = {arm: [] for arm in ARMS}, {arm: 0 for arm in ARMS}
    print("| 条件 | 回 | 移った表現（手順ごと） | 最後に残った表現 | 事実 | 検査 | 入力 / 書込 / 読込 / 出力 | 秒 |\n" + "|---" * 8 + "|")
    for arm in ARMS:
        for t in sorted(int(k.split("-")[1]) for k in folders if k.startswith(arm + "-")):
            log = a.out / f"{arm}-{t}.jsonl"
            rows = [json.loads(line) for line in log.read_text().splitlines()] if log.exists() else []
            if len(rows) < len(STEPS):
                failed[arm] += 1
                continue
            done[arm].append(t)
            texts = [(a.out / f"{arm}-{t}-{r['step']}.md").read_text() for r in rows]
            facts = [f for s in STEPS for f in s["facts"]]
            folder = a.out / "repos" / folders[f"{arm}-{t}"]
            check = subprocess.run([ROOT / "target/release/suikou", "check", DOC, "--quiet", "--fail-on", "warning"],
                                   cwd=folder, capture_output=True).returncode
            print("|", arm, "|", t, "|", " ".join(str(len(leaked(x))) for x in texts), "|",
                  "、".join(leaked(texts[-1])) or "なし", "|", f"{sum(bool(re.search(f, texts[-1])) for f in facts)}/{len(facts)}",
                  "|", check, "|", " / ".join(map(str, tokens(rows))), "|", round(sum(r["seconds"] for r in rows)), "|")
    print("\n失敗した実行:", failed)
    if a.pairs:
        pairs(a.out, a.pairs, done)


if __name__ == "__main__":
    main()
