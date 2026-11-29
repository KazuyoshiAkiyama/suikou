# suikou

suikou is a linter and authoring harness for Japanese and English technical documentation.

Technical documentation produced by generative AI exhibits recurring issues beyond vocabulary selection. In a section built entirely out of bullet points, for example, nothing in the text says how the items relate to one another. Topics also change from sentence to sentence, so that each sentence is correct while the thinking never advances from one to the next. suikou detects these patterns and helps revise the text into documentation whose reasoning a reader can follow and which stays maintainable.

[日本語](README.md) · [Documentation](https://kazuyoshiakiyama.github.io/suikou/en/)

[![CI](https://github.com/KazuyoshiAkiyama/suikou/actions/workflows/ci.yml/badge.svg)](https://github.com/KazuyoshiAkiyama/suikou/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/KazuyoshiAkiyama/suikou)](https://github.com/KazuyoshiAkiyama/suikou/releases)
[![Docs](https://img.shields.io/badge/docs-GitHub%20Pages-blue)](https://kazuyoshiakiyama.github.io/suikou/)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)

## Review what was written, in the browser

suikou treats checking and human review as one flow. `suikou review` serves the built documentation site as it is and lets a reader place comments on a word, a sentence, or a paragraph while reading in the browser. Each comment is resolved to a file, line, and column in the source and recorded, so a generative model can tell from the record alone where to edit and how.

![The suikou review screen. Changed words are red, hovering shows what stood there before, and the list of comments is at the lower right](docs/images/review.png)

- **Changed text turns red.** The comparison runs by sentence and word rather than by line, so replacing one word turns only that word red. Hovering over red text shows what stood there before.
- **Comments stay with their position in the source.** Records are TOML files under `.suikou/review/`, and `suikou review --list` prints them as `file:line:column`. The source is never rewritten.
- **Documents outside the site can be included.** A README or a `SKILL.md` can be lined up on the same screen for the review only.
- **It does not depend on the generator.** The script is injected into built HTML, so output from generators other than Zensical works too. There are no extra dependencies.

```sh
suikou review docs/site --content docs/content
```

## How it works

### Rules backed by measurements or published standards

Every rule in suikou derives from empirical measurement or a published style standard rather than intuition. Quantitative evaluation disproves most intuitive assumptions about writing style. Translationese research and AI-prose research reached this same conclusion independently across two separate lines of inquiry.

Threshold measurements are stored in `corpus/baselines.toml`. Evaluated metrics that were rejected are documented in the same file along with the rationale for excluding them. The coefficient of variation of sentence length, for instance, was dropped because it cannot be told apart from translated Japanese. With the reason written down, nobody tests the same hypothesis twice.

### Positional diagnostics and document-wide guidance

Line- and sentence-level checks evaluate binary conditions and report an exact source position. Document-wide checks measure properties across the full file without a source position, because most of them identify omitted elements that have no specific location.

This separation enables resolving all findings in one run and one edit. Positional findings specify where to make changes, while document-wide guidance specifies how to revise the text. Producing both outputs together removes the need for separate lint-and-fix passes per layer.

### Guidance before writing, a prompt right after, a check at the end

The mechanism is divided into three layers by how strongly each one asks. `brief` and the skills give guidance before writing, hooks prompt a check of each paragraph's intent right after a write, and `check` gives the verdict on what was written. A verdict alone does not improve a document, so the aim is a first draft that is already good, with the check left to make small corrections.

The layers are separate because the requirements differ in nature. If the requirement that later sentences of a paragraph show their relation to the previous one were a condition for failing, 84% of two-sentence paragraphs in professional Japanese translation would fail it. That requirement is therefore returned by the hook as a prompt, and `check` handles only what can be decided as yes or no.

### Maintainability rules independent of AI style

Rules M1 through M7 are derived from the Google developer documentation style guide. Because these rules address documentation flaws that predate generative AI, they remain valid regardless of how language models evolve. This independence allows the maintainability layer to be used standalone; documentation authored before generative AI existed violates the same rules in the same ways.

## Install

An install script picks the build that matches your machine, verifies its checksum and places it in `~/.local/bin`.

```sh
curl -fsSL https://raw.githubusercontent.com/KazuyoshiAkiyama/suikou/main/install.sh | sh
```

Pass arguments to choose a different version or directory.

```sh
curl -fsSL https://raw.githubusercontent.com/KazuyoshiAkiyama/suikou/main/install.sh \
  | sh -s -- --version v0.5.0 --dir ~/bin
```

To read the script before running it, save it first. Piping straight into a shell runs whatever arrives.

```sh
curl -fsSL -o install.sh https://raw.githubusercontent.com/KazuyoshiAkiyama/suikou/main/install.sh
less install.sh
sh install.sh
```

The script checks the archive against SHA256SUMS and installs nothing if they disagree. Where the artifacts came from can be verified through GitHub's build provenance.

```sh
gh attestation verify suikou-v0.5.0-x86_64-unknown-linux-gnu.tar.xz --repo KazuyoshiAkiyama/suikou
```

To install by hand, take an archive from GitHub Releases. Each archive bundles the dictionary, so nothing is downloaded afterwards.

```sh
tar xf suikou-v<version>-<target>.tar.xz
cd suikou-v<version>-<target>
install -m 755 suikou ~/.local/bin/
suikou selftest
```

Two Linux builds are published. Take the glibc build where glibc is present, since musl's allocator costs throughput. Take the musl build where glibc is absent, as on Alpine. The script makes this choice for you.

On Windows, unpack the zip archive and place `suikou.exe` in a directory on PATH.

`suikou selftest` loads the dictionary and runs an analysis, so a binary built without one fails here. Reading the version string alone would not catch that, because a dictionary with no reachable path is dropped by the linker.

To install from source, enable the feature.

```sh
cargo install --git https://github.com/KazuyoshiAkiyama/suikou suikou-cli --features lindera-unidic
```

## Usage

Start a new document by determining its document type. Interactive prompts identify the classification in at most two steps.

```sh
suikou doctype
```

Next, create a structural outline before drafting prose.

```sh
suikou plot docs/guide.md --doctype howto
```

This command generates the section headings and the guiding question for each section under `.suikou/plans/`. Write a one-line claim for each section and confirm approval before drafting the body text. Exclude these plan files from version control because they record intermediate planning rather than a final deliverable.

Generate model instructions for the selected document type so that each section's guiding question and affirmative writing rules appear before any prohibitions.

```sh
suikou brief --doctype howto --lang en
```

Run checks against the drafted document. The report consists of guidance derived from the document as a whole and of individual findings with positions, so read both and apply the fixes in one pass.

```sh
suikou check docs/guide.md
```

With Claude Code, registering the hook prompts a check of paragraph intent right after a Markdown file is written. The following command prints the JSON to register.

```sh
suikou hook config
```

To review a built site, use `review`. Reading the page in a browser, you attach comments to a word, a line, or a block, and each one is resolved to a position in the source and recorded under `.suikou/review/`. The source is never rewritten.

```sh
suikou review docs/site --content docs/content
suikou review --list --content docs/content
```

Uncommitted changes are shown in red, and hovering over red text shows what stood there before. Pass a base such as `--since v0.4.0` to highlight what changed since that revision.

`suikou mcp` launches an MCP server communicating via JSON-RPC 2.0 over stdio and supporting `initialize`, `tools/list`, and `tools/call`. By exposing `check` and `brief` as tools, it enables MCP-compatible agents to invoke the same evaluation logic as the CLI without parsing terminal output.

```sh
suikou mcp
```

Configure an MCP client to connect by specifying `suikou` as the command and `mcp` as its argument in the client's server configuration.

See the [documentation](https://kazuyoshiakiyama.github.io/suikou/en/) for complete installation and usage instructions.

## Documentation

The documentation is published at <https://kazuyoshiakiyama.github.io/suikou/>. The cover page is the entry point to each language, and both the English and the Japanese editions can be read there.

| Page | Overview |
|---|---|
| [Writing](https://kazuyoshiakiyama.github.io/suikou/en/writing/) | The writing workflow, how sentences are put together, word selection, and README structure |
| [Tuning](https://kazuyoshiakiyama.github.io/suikou/en/tuning/) | Deriving thresholds again from measurements of your own documents |
| [Design](https://kazuyoshiakiyama.github.io/suikou/en/design/) | Overall architecture, the Japanese-language background, and the measurements supporting it |
| [Metrics](https://kazuyoshiakiyama.github.io/suikou/en/metrics/) | Formal definitions of every metric and rule |
| [Development](https://kazuyoshiakiyama.github.io/suikou/en/development/) | Build procedures and the invariants to keep |
| [Decisions](https://kazuyoshiakiyama.github.io/suikou/en/decisions/) | Rationale for each design decision |
| [License](https://kazuyoshiakiyama.github.io/suikou/en/license/) | Terms of distribution and third-party material |

The sources are under `docs/content/` and build with Zensical. To read them locally, run the following.

```sh
cd docs && zensical serve
```

Agent skills are under `skills/`: `suikou` covers usage, `ja-style` covers Japanese style, and `figures` covers the conventions for figures.

## Status

All planned subcommands are implemented except `daemon`, which was rejected because startup takes only a few milliseconds and a resident process would yield no meaningful performance gain. The test suite, fmt, and clippy pass under both the default features and `--features lindera-unidic`. Golden tests enforce identical counts across the Rust rules, the textlint rules, and the reference implementation.

Component-level status is tracked in `CLAUDE.md` rather than duplicated here, because a second copy diverges from the source of truth; an earlier copy in this file was behind by five parts before it was removed.

## Third-party material

[NOTICE.md](NOTICE.md) lists the third-party material in this repository and how it is handled: the Zensical output and Lucide icons inside the test fixture, where the reference corpora come from, and the prior work the vocabulary rules draw on.

## License

Dual-licensed under MIT or Apache-2.0, at your option.
