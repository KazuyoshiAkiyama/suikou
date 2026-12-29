#!/usr/bin/env python3
"""Create a working tree, used only for a review, that adds documents from outside the document tree.

Documents that are not published on the documentation site, such as README and SKILL.md, can then be
reviewed on the same screen. The original configuration and documents are not modified. The working
tree contains symbolic links to the real files, therefore the positions and the redline diffs that
`suikou review` records refer to the real files and not to the links.

The script supports a Zensical `zensical.toml` that contains `nav = [...]`. For other generators,
create the same structure manually: place links to the real files in the document directory, and add
them to the navigation.

Relative links between documents listed in the same `--section` resolve, except these:
  - links to a `README.md`, because the script renames that file to `readme.md`
  - links whose path contains a directory or file name that starts with `.`, because the script
    removes the leading `.`
  - links from or to a document outside the current directory, unless both documents are in the same
    directory, because the script retains only the file name of a document outside the current directory
Links to anything else break: a document in another `--section`, a document that is not listed, a
document of the document tree, an image, or a source file. The build still succeeds. Zensical warns
about a broken link to a Markdown file, but not about a broken link to another kind of file.

Usage:
  python3 review_tree.py --config docs/zensical.toml --out .suikou/review-site \\
      --section "ドキュメントツリー外（日本語）" README.md CLAUDE.md skills/suikou/SKILL.md \\
      --section "Outside the tree (English)" README.en.md

The script does not use external libraries.
"""
import argparse
import os
import pathlib
import re
import shutil
import sys


def parse(argv):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--config", required=True, help="the original zensical.toml")
    ap.add_argument("--out", required=True, help="directory in which to create the working tree; it is deleted and recreated on every run")
    ap.add_argument("--section", nargs="+", action="append", required=True,
                    metavar=("TITLE", "DOCUMENT"),
                    help="title of a navigation section, and the documents to list in it")
    return ap.parse_args(argv)


def setting(text, key, default):
    m = re.search(rf'^{key}\s*=\s*"([^"]*)"', text, flags=re.M)
    return m.group(1) if m else default


def nav_end(text):
    """Return the position of the bracket that closes `nav = [`. Brackets inside strings are not counted."""
    m = re.search(r"^nav\s*=\s*\[", text, flags=re.M)
    if not m:
        sys.exit("the configuration does not contain nav = [...]; cannot determine where to add the navigation entries")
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
    sys.exit("the closing bracket of nav was not found")


def placed(src, here):
    """Return the path in the working tree. The hierarchy below the current directory is preserved. For a
    document outside the current directory, only the file name is retained."""
    try:
        rel = src.relative_to(here)
    except ValueError:
        rel = pathlib.Path(src.name)
    # The generator treats README.md as the index page of its directory, and the source can then not be
    # identified from the URL.
    if rel.name == "README.md":
        rel = rel.with_name("readme.md")
    # The generator does not read directories whose names start with `.`. Remove the leading `.` so that
    # documents under `.suikou/` can be listed.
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
        sys.exit("the working tree must not overlap the document directory")
    if out.exists():
        shutil.rmtree(out)
    content = out / "content"

    # The generator does not follow links to directories. Create a link for each file.
    for src in sorted(docs.rglob("*")):
        if src.is_file():
            dst = content / src.relative_to(docs)
            dst.parent.mkdir(parents=True, exist_ok=True)
            os.symlink(src, dst)

    entries = []
    for n, (title, *files) in enumerate(args.section, 1):
        if not files:
            sys.exit(f"section '{title}' does not contain any documents")
        rows = []
        for f in files:
            src = pathlib.Path(f).resolve()
            if not src.is_file():
                sys.exit(f"{f} does not exist")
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

    # Resolve relative include paths against the location of the original configuration.
    def absolute(m):
        paths = re.findall(r'"([^"]*)"', m.group(2))
        return m.group(1) + ", ".join(f'"{(base / p).resolve()}"' for p in paths) + m.group(3)
    text = re.sub(r"(base_path\s*=\s*\[)([^\]]*)(\])", absolute, text)

    (out / config.name).write_text(text, encoding="utf-8")
    here = pathlib.Path.cwd()
    shown = os.path.relpath(out, here)
    print(f"Created {shown}. Run the following commands in order.")
    print(f"  (cd {shown} && zensical build)")
    print(f"  suikou review {shown}/site --content {shown}/content")


if __name__ == "__main__":
    main(sys.argv[1:])
