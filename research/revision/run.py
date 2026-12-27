"""同じ修正の列を4つの条件で適用し、手順ごとの文書とトークン数を保存する。

条件は、修正を依頼する文章と、修正するセッションの組である。
- main: 通常のセッションを続けて、会話の口調の依頼を渡す。
- talk: 1つの suikou-writer を続けて、会話の口調の依頼を渡す。
- brief: 1つの suikou-writer を続けて、要点だけの依頼を渡す。
- fresh: 修正ごとに新しい suikou-writer を起動して、要点だけの依頼を渡す。

隣り合う条件は、書き手の指示、依頼の文章、セッションのうち1つだけが異なる。

使い方: python3 research/revision/run.py <最初のフォルダ> <出力先> [--trials 3] [--steps 5]
"""
import argparse
import json
import os
import pathlib
import shutil
import subprocess
from concurrent.futures import ThreadPoolExecutor

ROOT = pathlib.Path(__file__).resolve().parents[2]
STEPS = json.loads(pathlib.Path(__file__).with_name("steps.json").read_text())
WRITER = "suikou:suikou-writer"
ARMS = {
    "main": {"text": "talk", "resume": True, "agent": None},
    "talk": {"text": "talk", "resume": True, "agent": WRITER},
    "brief": {"text": "brief", "resume": True, "agent": WRITER},
    "fresh": {"text": "brief", "resume": False, "agent": WRITER},
}
FOLDERS = ["suzume", "kamome", "tsugumi", "hiwa", "mejiro", "shijukara", "uguisu", "sekirei", "kawasemi",
           "hibari-docs", "enaga", "misosazai"]
DOC = "docs/hibari.md"
TOOLS = ["Read", "Edit", "Write", "Glob", "Grep", "Skill", "Bash(suikou *)", "Bash(~/.local/bin/suikou *)", "Bash(echo *)", "mcp__plugin_suikou_suikou__check"]


def ask(folder, prompt, arm, session):
    cmd = ["claude", "-p", prompt, "--output-format", "json", "--model", "sonnet", "--setting-sources", "project",
           "--plugin-dir", str(ROOT), "--permission-mode", "acceptEdits", "--disallowedTools", "Agent",
           "--allowedTools", *TOOLS]
    if arm["agent"]:
        cmd += ["--agent", arm["agent"]]
    if session:
        cmd += ["--resume", session]
    env = dict(os.environ, PATH=f"{ROOT / 'target/release'}:{os.environ['PATH']}")
    out = subprocess.run(cmd, cwd=folder, env=env, capture_output=True, text=True, timeout=900)
    reply = json.loads(out.stdout) if out.stdout else {}
    if out.returncode or reply.get("is_error"):
        raise RuntimeError(f"{folder.name}: {out.stderr[-400:]} {str(reply)[:400]}")
    return reply


def trial(first, out, name, number, folder, steps):
    arm = ARMS[name]
    shutil.copytree(first, folder)
    session, rows = None, []
    for i, step in enumerate(steps, 1):
        before = (folder / DOC).read_text()
        reply = ask(folder, f"{DOC} の修正をお願いします。\n\n{step[arm['text']]}", arm, session)
        if arm["resume"]:
            session = reply["session_id"]
        after = (folder / DOC).read_text()
        (out / f"{name}-{number}-{i}.md").write_text(after)
        rows.append({"arm": name, "trial": number, "step": i, "session": reply["session_id"],
                     "changed": before != after, "turns": reply["num_turns"], "seconds": reply["duration_ms"] / 1000,
                     "denied": len(reply.get("permission_denials", [])), "usage": reply["usage"]})
        with (out / f"{name}-{number}.jsonl").open("a") as f:
            f.write(json.dumps(rows[-1]) + "\n")
    return rows


def main():
    p = argparse.ArgumentParser()
    p.add_argument("first", type=pathlib.Path)
    p.add_argument("out", type=pathlib.Path)
    p.add_argument("--trials", type=int, default=3)
    p.add_argument("--steps", type=int, default=len(STEPS))
    a = p.parse_args()
    a.out.mkdir(parents=True)
    jobs = [(n, t) for t in range(1, a.trials + 1) for n in ARMS]
    folders = {f"{n}-{t}": FOLDERS[i] for i, (n, t) in enumerate(jobs)}
    (a.out / "folders.json").write_text(json.dumps(folders))
    with ThreadPoolExecutor(len(jobs)) as pool:
        runs = [pool.submit(trial, a.first, a.out, n, t, a.out / "repos" / folders[f"{n}-{t}"], STEPS[:a.steps])
                for n, t in jobs]
    for (n, t), run in zip(jobs, runs):
        error = run.exception()
        print(n, t, f"失敗: {error}" if error else "完了")


if __name__ == "__main__":
    main()
