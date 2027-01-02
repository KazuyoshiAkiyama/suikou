# CLAUDE.md

CLAUDE.md is the document that agents working in this repository consult for the judgments that tests and checks cannot enforce. The rules that the tests and `suikou check` enforce are not listed here.

## Project overview

suikou is a linter and harness for Japanese and English technical documents. It detects the tendencies that are characteristic of technical documents written by generative AI, and makes documents easier to maintain. Unfinished work is listed in `TASKS.md`.

| Document | Content |
|---|---|
| `docs/content/*/design.md` | The overall design, and the measured values with their grounds |
| `docs/content/*/metrics.md` | The exact definition of each metric and rule |
| `docs/content/*/decisions.md` | The background of the design decisions |
| `docs/content/*/writing.md` | The writing conventions, and the procedure for selecting words |
| `docs/content/*/development.md` | The development procedure, and the invariants to maintain |

## Build and test

```sh
cargo test --all                           # Fast, because it does not include morphological analysis. Run this first
cargo test --all --features lindera-unidic # Slow, because it includes the dictionary
cargo fmt --all
cargo clippy --all-targets -- -D warnings
```

`crates/suikou-core/tests/invariants.rs` and the tests of each module check the invariants of the code. When a test fails, correct the code, not the test.

Read `TESTS.md` before you create, change, or review a test. It is the standard for writing and reviewing tests in this repository.

## Adding rules based on measurement

**This is the most important constraint in this repository.**

Most hypotheses about the features of a writing style that are formed by intuition do not hold when they are verified. When you add a rule, present a measured value or a convention from a written style guide as its ground. In the measurement, count the firing rate in both human documents and AI documents. When you replace a word, also count its occurrences in the reference corpus first. The procedure is in the section 「選定の手順」 (selection procedure) of `docs/content/ja/writing.md`.

Do not make minimizing a metric the goal. D-27 records a case where the writing style deteriorated because words were replaced with native Japanese (wago, 和語) verbs to bring the ratio of Sino-Japanese words (漢語率) close to zero.

## Updating dependency versions

When you update a version, confirm that the version exists on crates.io before you write it. If you updated lindera, make the `verify_schema` test pass.

## Writing documents

Have the `suikou-writer` subagent write the documents and the text that affects how suikou behaves. This covers the documents in `docs/content/`, the READMEs, the files in `skills/`, `agents/*.md`, and the text that `brief` and the hooks output. The reason is that when a session that has the context of a conversation writes directly, the words and the style used in the conversation carry over into the document (D-93). Include in the request the output path, the language, the document type, and the path of the file that states the facts. Pass the facts in a file, not in the text of the request. The session that performed a measurement may write the decision records and the measurement results directly.

When you create a document from scratch, run `suikou plot <path> --doctype <type>` before writing the body, state the claim of every section in one line, and obtain the user's approval. Ask the user about any paragraph whose intent is not settled.

Check the written document with the following command. The condition for passing is 0 errors and 0 warnings. CI runs the same check.

```sh
suikou check <path> --quiet --fail-on warning
```

To relax a threshold or a rule, write the change in `.suikou/profile.toml` with a `reason`. This setting records an agreement with the user; therefore, do not relax anything on your own judgment.

## Recording decisions and work

Append any matter on which judgment was divided during design or implementation to `docs/content/*/decisions.md`. Write values whose grounds you are not certain of, and the options that were not adopted, in the decision record as well, not in code comments. Write remaining work in `TASKS.md`, and delete completed tasks.
