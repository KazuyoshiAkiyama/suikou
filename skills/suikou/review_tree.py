#!/usr/bin/env python3
"""レビューのときだけ、文書のツリーの外にある文書を並べた作業用のツリーを作る。

README や SKILL.md のように文書サイトへ載せない文書も、同じ画面でレビューできるようにする。
元の設定と文書には手を加えない。作業用のツリーには実ファイルへのシンボリックリンクを置くため、
`suikou review` が記録する位置と赤字の差分は、リンクではなく実ファイルを指す。

対象は Zensical の `zensical.toml` で、`nav = [...]` を持つ設定である。ほかの生成器では、
同じ構成を手動で作る。文書のディレクトリへ実ファイルへのリンクを置き、目次へ足す。

使い方:
  python3 review_tree.py --config docs/zensical.toml --out .suikou/review-site \\
      --section "ドキュメントツリー外（日本語）" README.md CLAUDE.md skills/suikou/SKILL.md \\
      --section "Outside the tree (English)" README.en.md

外部のライブラリは使わない。
"""
import argparse
import os
import pathlib
import re
import shutil
import sys


def parse(argv):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--config", required=True, help="元の zensical.toml")
    ap.add_argument("--out", required=True, help="作業用のツリーを作るディレクトリ。毎回作り直す")
    ap.add_argument("--section", nargs="+", action="append", required=True,
                    metavar=("題", "文書"), help="目次の節の題と、そこへ並べる文書")
    return ap.parse_args(argv)


def setting(text, key, default):
    m = re.search(rf'^{key}\s*=\s*"([^"]*)"', text, flags=re.M)
    return m.group(1) if m else default


def nav_end(text):
    """`nav = [` に対応する閉じ括弧の位置を返す。文字列の中の括弧は数えない。"""
    m = re.search(r"^nav\s*=\s*\[", text, flags=re.M)
    if not m:
        sys.exit("設定に nav = [...] が無い。目次へ足す場所を決められない")
    depth, quote, i = 0, None, m.end() - 1
    while i < len(text):
        c = text[i]
        if quote:
            if c == quote:
                quote = None
        elif c in "\"'":
            quote = c
        elif c == "[":
            depth += 1
        elif c == "]":
            depth -= 1
            if depth == 0:
                return i
        i += 1
    sys.exit("nav の閉じ括弧が見つからない")


def placed(src, here):
    """作業用のツリーでの経路を返す。元の階層を保つため、並べた文書どうしの相対リンクがそのまま通る。"""
    try:
        rel = src.relative_to(here)
    except ValueError:
        rel = pathlib.Path(src.name)
    # 生成器は README.md をディレクトリの表紙として扱い、URL から原文を特定できなくなる。
    if rel.name == "README.md":
        rel = rel.with_name("readme.md")
    # 生成器は `.` で始まるディレクトリを読まない。`.suikou/` の下の文書を並べられるように、先頭の `.` を除く。
    rel = pathlib.Path(*[part.lstrip(".") or part for part in rel.parts])
    return rel.as_posix()


def main(argv):
    args = parse(argv)
    config = pathlib.Path(args.config).resolve()
    base = config.parent
    text = config.read_text(encoding="utf-8")
    docs = (base / setting(text, "docs_dir", "docs")).resolve()
    out = pathlib.Path(args.out).resolve()
    if out == docs or out in docs.parents or docs in out.parents:
        sys.exit("作業用のツリーを文書のディレクトリと重ねてはならない")
    if out.exists():
        shutil.rmtree(out)
    content = out / "content"

    # 生成器はディレクトリへのリンクを辿らない。ファイルごとにリンクを置く。
    for src in sorted(docs.rglob("*")):
        if src.is_file():
            dst = content / src.relative_to(docs)
            dst.parent.mkdir(parents=True, exist_ok=True)
            os.symlink(src, dst)

    entries = []
    for n, (title, *files) in enumerate(args.section, 1):
        if not files:
            sys.exit(f"節「{title}」に文書が無い")
        rows = []
        for f in files:
            src = pathlib.Path(f).resolve()
            if not src.is_file():
                sys.exit(f"{f} が無い")
            rel = f"outside-{n}/{placed(src, pathlib.Path.cwd().resolve())}"
            dst = content / rel
            dst.parent.mkdir(parents=True, exist_ok=True)
            os.symlink(src, dst)
            rows.append(f'      {{ "{f}" = "{rel}" }},')
        entries.append(f'  {{ "{title}" = [\n' + "\n".join(rows) + "\n  ] },\n")

    end = nav_end(text)
    head = text[:end].rstrip()
    if not head.endswith(("[", ",")):
        head += ","
    text = head + "\n" + "".join(entries) + text[end:]
    text = re.sub(r'^docs_dir\s*=.*$', 'docs_dir = "content"', text, flags=re.M)
    text = re.sub(r'^site_dir\s*=.*$', 'site_dir = "site"', text, flags=re.M)

    # 相対の経路で書かれた取り込み元は、元の設定の場所を基準に直す。
    def absolute(m):
        paths = re.findall(r'"([^"]*)"', m.group(2))
        return m.group(1) + ", ".join(f'"{(base / p).resolve()}"' for p in paths) + m.group(3)
    text = re.sub(r"(base_path\s*=\s*\[)([^\]]*)(\])", absolute, text)

    (out / config.name).write_text(text, encoding="utf-8")
    here = pathlib.Path.cwd()
    shown = os.path.relpath(out, here)
    print(f"{shown} を作った。次の順に実行する。")
    print(f"  (cd {shown} && zensical build)")
    print(f"  suikou review {shown}/site --content {shown}/content")


if __name__ == "__main__":
    main(sys.argv[1:])
