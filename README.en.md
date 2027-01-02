# suikou

suikou is a linter and authoring harness for Japanese and English technical writing. It detects the habits that show up in technical documentation written by generative AI, and treats guidance before writing and checking afterwards as one flow.

[日本語](README.md) · [Documentation](https://kazuyoshiakiyama.github.io/suikou/en/)

[![CI](https://github.com/KazuyoshiAkiyama/suikou/actions/workflows/ci.yml/badge.svg)](https://github.com/KazuyoshiAkiyama/suikou/actions/workflows/ci.yml)
[![Pages](https://github.com/KazuyoshiAkiyama/suikou/actions/workflows/pages.yml/badge.svg)](https://github.com/KazuyoshiAkiyama/suikou/actions/workflows/pages.yml)
[![Release](https://img.shields.io/github/v/release/KazuyoshiAkiyama/suikou)](https://github.com/KazuyoshiAkiyama/suikou/releases)
[![Docs](https://img.shields.io/badge/docs-GitHub%20Pages-blue)](https://kazuyoshiakiyama.github.io/suikou/)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)

![The suikou review screen. Changed words are red, hovering shows what stood there before, and the list of comments is at the lower right](docs/images/review.png)

## Before/After

**Before** (20 findings)

````markdown
## 5. Rotation Triggers

`tsubame run` evaluates the trigger configured in `tsubame.toml`:

- **Size:** rotate when the active log file reaches the configured rotation size (default 100 MiB).
- **Date:** rotate when the configured date boundary has passed since the last rotation.

If the condition is not met, `run` exits without changing anything. `tsubame status` reports the same condition so that an operator can see when the next rotation will occur.
````

**After** (0 findings)

````markdown
## Rotation Triggers

The trigger is set in `tsubame.toml`, and `tsubame run` evaluates it. The available triggers are listed here.

- **Size:** rotate when the active log file reaches the configured rotation size (default 100 MiB).
- **Date:** rotate when the configured date boundary has passed since the last rotation.

If the condition is not met, `run` exits without changing anything. `tsubame status` reports the same condition so that an operator can see when the next rotation will occur.
````

Before is a passage of a design document that Claude Sonnet wrote with no skills and no context. After is the same document, revised by a separate session that had only the suikou skills. The full texts and the prompts are in [`examples/before-after/`](examples/before-after/).

## Highlights

- **Only rules that rest on measurement.** Every rule is grounded in measurements of human and AI documents or in a published style guide. Metrics that were not adopted are recorded with their reasons.
- **One check, one revision.** `check` returns findings with positions together with guidance derived from the document as a whole, in a single report.
- **Structure and guidance before writing.** `plot` prints the structure for each document type and `brief` prints the guidance to read first. The first draft comes out with its structure in place, which leaves the check with small corrections.
- **Review in the browser.** `review` serves the built documentation site and records the comments a reader places, each with its file, line, and column in the source. Changes are shown in red, word by word.
- **Checks how sentences connect.** Beyond word choice, it checks whether each topic links to the previous sentence and whether the prose leans on chained clauses.
- **A single binary.** The Japanese dictionary is bundled, and neither Node.js nor Python is needed. It also runs as an MCP server.

## Installation

With Claude Code, install suikou as a plugin. The one command below adds the `suikou` command, the skills, the hook and the MCP server.

```sh
claude plugin install suikou --marketplace KazuyoshiAkiyama/suikou
```

After that, a request to Claude Code such as "check this document with suikou and fix it" is enough.

Outside Claude Code, the script below installs the `suikou` command. The binary is self-contained, with the Japanese dictionary bundled, so it needs neither Node.js nor Python to run.

```sh
curl -fsSL https://raw.githubusercontent.com/KazuyoshiAkiyama/suikou/main/install.sh | sh
suikou check README.md
```

The command below updates an installed `suikou` to the latest release.

```sh
suikou update
```

Messages and the `check` report are in English unless the locale is Japanese, and the environment variable `SUIKOU_LANG` overrides the locale. A Japanese document can therefore be checked with an English report, as the [installation documentation](https://kazuyoshiakiyama.github.io/suikou/en/install/) describes.

See the [installation documentation](https://kazuyoshiakiyama.github.io/suikou/en/install/) for installing on Windows, choosing a version, verifying where the artifacts came from, and building from source.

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

The Claude Code plugin adds the items below.

| What it adds | What it gives |
|---|---|
| `suikou` command | Fetches the build that matches the machine on its first run |
| `suikou` skill | The steps for writing a technical document and checking it |
| `ja-style` skill | The style conventions for Japanese technical documents |
| `en-style` skill | The style conventions for English technical documents |
| `figures` skill | The conventions for figures in technical documents |
| `damnatio-memoriae` skill | The steps for removing stale instructions and remnants, including mentions and the removal instruction itself |
| `damnatio-memoriae-full` skill | The steps for removing a target by rewriting git history (explicit instruction only) |
| `suikou-writer` agent | Writes a document from a clean context and checks it |
| hook | A prompt to check paragraph intent right after a write |
| MCP server | `check` and `brief` as tools |

To use `suikou-writer`, type `@agent-suikou:suikou-writer`, or ask for it by name, as in "write the README with suikou-writer".

For an agent other than Claude Code, the skills alone can be added. Install the `suikou` command with `install.sh` first.

```sh
npx skills add KazuyoshiAkiyama/suikou
```

See the [design documentation](https://kazuyoshiakiyama.github.io/suikou/en/design/) for how the layers divide the work.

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
