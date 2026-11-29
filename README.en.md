# suikou

suikou is a linter and authoring harness for Japanese and English technical writing. It detects the habits that show up in technical documentation written by generative AI, and treats guidance before writing, checking afterwards, and human review as one flow.

[日本語](README.md) · [Documentation](https://kazuyoshiakiyama.github.io/suikou/en/)

[![CI](https://github.com/KazuyoshiAkiyama/suikou/actions/workflows/ci.yml/badge.svg)](https://github.com/KazuyoshiAkiyama/suikou/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/KazuyoshiAkiyama/suikou)](https://github.com/KazuyoshiAkiyama/suikou/releases)
[![Docs](https://img.shields.io/badge/docs-GitHub%20Pages-blue)](https://kazuyoshiakiyama.github.io/suikou/)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)

![The suikou review screen. Changed words are red, hovering shows what stood there before, and the list of comments is at the lower right](docs/images/review.png)

## Highlights

- **Only rules that rest on measurement.** Every rule is grounded in measurements of human and AI documents or in a published style guide. Metrics that were not adopted are recorded with their reasons.
- **One check, one revision.** `check` returns findings with positions together with guidance derived from the document as a whole, in a single report.
- **Structure and guidance before writing.** `plot` prints the structure for each document type and `brief` prints the guidance to read first. The first draft comes out with its structure in place, which leaves the check with small corrections.
- **Review in the browser.** `review` serves the built documentation site and records the comments a reader places, each with its file, line, and column in the source. Changes are shown in red, word by word.
- **Checks how sentences connect.** Beyond word choice, it checks whether each topic links to the previous sentence and whether the prose leans on chained clauses.
- **A single binary.** The Japanese dictionary is bundled, and neither Node.js nor Python is needed. It also runs as an MCP server.

## Installation

```sh
curl -fsSL https://raw.githubusercontent.com/KazuyoshiAkiyama/suikou/main/install.sh | sh
```

The script picks the build that matches the machine, verifies the checksum, and places the binary in `~/.local/bin`. Linux, macOS, and Windows are supported.

See the [installation documentation](https://kazuyoshiakiyama.github.io/suikou/en/install/) for choosing a version, verifying where the artifacts came from, installing by hand, and building from source.

## Usage

Settle the structure, write the prose, and check once at the end.

```sh
suikou doctype                               # choose the document type
suikou plot docs/guide.md --doctype howto    # settle the structure before writing
suikou brief --doctype howto --lang en       # read the guidance before writing
suikou check docs/guide.md                   # check what was written
```

The report from `check` consists of guidance for the revision and a list of places to fix.

```text
## Guidance

- Move content out of bullet lists back into prose

## What to fix

### The lead-in binds to the items — maint/list-lead-in (1)

- L12:1 "Use it for:"
```

See the [writing documentation](https://kazuyoshiakiyama.github.io/suikou/en/writing/) for the workflow and its standards, and the [tuning documentation](https://kazuyoshiakiyama.github.io/suikou/en/tuning/) for fitting thresholds to your own documents.

## Review

`review` serves the built documentation site as it is. A reader places comments on a word, a sentence, or a paragraph while reading in the browser.

```sh
suikou review docs/site --content docs/content   # serve
suikou review --list --content docs/content      # print the records as file:line:column
```

- Uncommitted changes turn red, and hovering over red text shows what stood there before.
- Comments are recorded under `.suikou/review/`. The source is never rewritten.
- Documents that are not published on the site, such as a README or a `SKILL.md`, can be lined up on the same screen.
- The script is injected into built HTML, so it does not depend on the generator.

See the [design documentation](https://kazuyoshiakiyama.github.io/suikou/en/design/) for how positions are resolved and how to line up documents from outside the site.

## Working with agents

With Claude Code, skills and hooks are used together. The skills under `skills/` give the steps for writing and review, and the hook prompts a check of paragraph intent right after a write.

```sh
suikou hook config   # print the JSON to register in .claude/settings.json
suikou mcp           # run as an MCP server
```

The MCP server exposes `check` and `brief` as tools. See the [design documentation](https://kazuyoshiakiyama.github.io/suikou/en/design/) for how the layers divide the work.

## Documentation

The documentation is published at <https://kazuyoshiakiyama.github.io/suikou/>.

| Page | Overview |
|---|---|
| [Install](https://kazuyoshiakiyama.github.io/suikou/en/install/) | Installation steps, verifying the artifacts, building from source |
| [Writing](https://kazuyoshiakiyama.github.io/suikou/en/writing/) | The writing workflow, how sentences are put together, word selection |
| [Tuning](https://kazuyoshiakiyama.github.io/suikou/en/tuning/) | Deriving thresholds again from measurements of your own documents |
| [Design](https://kazuyoshiakiyama.github.io/suikou/en/design/) | Overall architecture and the measurements supporting it |
| [Metrics](https://kazuyoshiakiyama.github.io/suikou/en/metrics/) | Formal definitions of every metric and rule |
| [Development](https://kazuyoshiakiyama.github.io/suikou/en/development/) | Build procedures and the invariants to keep |
| [Decisions](https://kazuyoshiakiyama.github.io/suikou/en/decisions/) | Rationale for each design decision |

## License

Licensed under either MIT or Apache-2.0, at your option. Third-party material and how it is handled are listed in [NOTICE.md](NOTICE.md).
