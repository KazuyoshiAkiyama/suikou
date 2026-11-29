# suikou

suikou is a linter and authoring harness for Japanese and English technical documentation.

Technical documentation produced by generative AI exhibits recurring issues beyond vocabulary selection: frequent figurative language, repetitive sentence endings, awkward clause transitions, and excessive detail that complicates maintenance. suikou detects these patterns and helps revise the text into maintainable documentation.

[日本語](README.md) · [Documentation](https://kazuyoshiakiyama.github.io/suikou/en/)

## How it works

### Rules backed by measurements or published standards

Every rule in suikou derives from empirical measurement or a published style standard rather than intuition. Quantitative evaluation disproves most intuitive assumptions about writing style. Translationese research and AI-prose research reached this same conclusion independently across two separate lines of inquiry.

Threshold measurements are stored in `corpus/baselines.toml`. Evaluated metrics that were rejected are documented in the same file along with the rationale for excluding them. The coefficient of variation of sentence length, for instance, was dropped because it cannot be told apart from translated Japanese. With the reason written down, nobody tests the same hypothesis twice.

### Positional diagnostics and document-wide guidance

Line- and sentence-level checks evaluate binary conditions and report an exact source position. Document-wide checks measure properties across the full file without a source position, because most of them identify omitted elements that have no specific location.

This separation enables resolving all findings in one run and one edit. Positional findings specify where to make changes, while document-wide guidance specifies how to revise the text. Producing both outputs together removes the need for separate lint-and-fix passes per layer.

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
  | sh -s -- --version v0.4.0 --dir ~/bin
```

To read the script before running it, save it first. Piping straight into a shell runs whatever arrives.

```sh
curl -fsSL -o install.sh https://raw.githubusercontent.com/KazuyoshiAkiyama/suikou/main/install.sh
less install.sh
sh install.sh
```

The script checks the archive against SHA256SUMS and installs nothing if they disagree. Where the artifacts came from can be verified through GitHub's build provenance.

```sh
gh attestation verify suikou-v0.4.0-x86_64-unknown-linux-gnu.tar.xz --repo KazuyoshiAkiyama/suikou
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

Run checks against the drafted document.

```sh
suikou check docs/guide.md
```

To review a built site, use `review`. Reading the page in a browser, you attach comments to a word, a line, or a block, and each one is resolved to a position in the source and recorded under `.suikou/review/`. The source is never rewritten.

```sh
suikou review docs/site --content docs/content
suikou review --list --content docs/content
```

Uncommitted changes are shown in red. Pass a base such as `--since v0.4.0` to highlight what changed since that revision.

`suikou mcp` launches an MCP server communicating via JSON-RPC 2.0 over stdio and supporting `initialize`, `tools/list`, and `tools/call`. By exposing `check` and `brief` as tools, it enables MCP-compatible agents to invoke the same evaluation logic as the CLI without parsing terminal output.

```sh
suikou mcp
```

Configure an MCP client to connect by specifying `suikou` as the command and `mcp` as its argument in the client's server configuration.

See the [documentation](https://kazuyoshiakiyama.github.io/suikou/en/) for complete installation and usage instructions.

## Documentation

Project documentation is stored in `docs/`, built with Zensical, and ships both English and Japanese from a single build. The cover page is the entry point to each language.

```sh
cd docs && zensical serve
```

| Page | Overview |
|---|---|
| design | Overall architecture and the empirical measurements supporting it |
| metrics | Formal definitions of every metric for porting to other implementations |
| decisions | Rationale for each design decision |
| writing | Conventions for word choice and README layout |
| development | Repository structure, build procedures, version pinning, and tokenizer handling |

Project constraints are documented in `CLAUDE.md`, and the sequence of work is tracked in `TASKS.md`.

## Status

All planned subcommands are implemented except `daemon`, which was rejected because startup takes only a few milliseconds and a resident process would yield no meaningful performance gain. The test suite, fmt, and clippy pass under both the default features and `--features lindera-unidic`. Golden tests enforce identical counts across the Rust rules, the textlint rules, and the reference implementation.

Component-level status is tracked in `CLAUDE.md` rather than duplicated here, because a second copy diverges from the source of truth; an earlier copy in this file was behind by five parts before it was removed.

## Third-party material

[NOTICE.md](NOTICE.md) lists the third-party material in this repository and how it is handled: the Zensical output and Lucide icons inside the test fixture, where the reference corpora come from, and the prior work the vocabulary rules draw on.

## License

Dual-licensed under MIT or Apache-2.0, at your option.
