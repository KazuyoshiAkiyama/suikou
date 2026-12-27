---
title: "Development"
doctype: "reference"
---

This reference lists the rules to keep when you develop in this repository. It covers the build, the pinning of dependency versions, the handling of the tokenizer, and the golden tests.

The rules listed here can be broken without breaking the build. A module that calls the tokenizer directly, for example, still works in a build that includes the dictionary. The problem appears only in a build without the dictionary, where the build fails to compile. That is why the rules are written down.

## Repository layout

| Path | Role |
|---|---|
| `crates/suikou-core` | The analysis library, holding the rules and the metrics |
| `crates/suikou-cli` | The command-line interface: `check`, `brief`, `plot`, `review`, `hook`, and `mcp` |
| `packages/` | The same local rules implemented as a textlint preset |
| `skills/` | The agent skills, divided into usage, Japanese style, and figure conventions |
| `research/` | The Python scripts for calibration and exploration |
| `corpus/` | The baseline data and the script that fetches the corpus |
| `docs/` | The Zensical documentation site, with figures under `docs/figures/` |

## Build and test workflow

Use the following commands to test and to run the static checks.

```sh
cargo test --all                           # without the tokenizer; fast, run this first
cargo test --all --features lindera-unidic # with the dictionary; slow
cargo fmt --all
cargo clippy --all-targets -- -D warnings
```

The default feature set does not include lindera. The tests therefore run without downloading the dictionary, and a change can be tested quickly.

To build the binary for distribution, name the feature for the tokenizer.

```sh
cargo build --release -p suikou-cli --features lindera-unidic
```

A build without the dictionary handles English only. When that build is asked to analyze Japanese, the build exits with an error; it does not return an empty result. `suikou selftest` shows which build is installed.

## Prohibition of git stash

Do not use `git stash` to put the working tree away in this repository. The prohibition covers `git stash`, `git stash push`, and `git stash save`, and also `git stash drop` and `git stash clear`.

Agents that run in parallel share one working tree. `git stash` puts away the uncommitted changes of all of them. An agent that reads a file while the changes are stashed rewrites the file from the old content, and the uncommitted changes are lost.

Use one of the following alternatives.

- To read the committed content, use `git show HEAD:<path>` or `git diff`.
- To do isolated work, create a separate working tree with `git worktree add`.

`git stash list` and `git stash show` are allowed. `git stash pop` and `git stash apply`, which restore stashed changes, are also allowed.

The script `.claude/hooks/deny-git-stash.sh` enforces the prohibition. The script is a PreToolUse hook of Claude Code for the Bash tool, and it needs `jq`. The hook rejects a command that contains a forbidden `git stash` and names the alternatives. The hook reads the entire command text, so a command that only mentions the words, such as a here-document that contains them, is also rejected. Write such text with a file-writing tool and not through the shell.

`.claude/settings.json` is not under version control. Each developer therefore registers the hook by adding the following entry to the `.claude/settings.json` of their own copy of the repository.

```json
{
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "Bash",
        "hooks": [
          { "type": "command", "command": "\"$CLAUDE_PROJECT_DIR\"/.claude/hooks/deny-git-stash.sh" }
        ]
      }
    ]
  }
}
```

`.claude/hooks/deny-git-stash.test.sh` checks the decisions of the hook, and CI runs it. The hook does not cover `git checkout`, `git restore`, or `git reset --hard`. The decision is recorded as D-112.

## Version pinning

Every dependency is pinned with `=`, and `Cargo.lock` is committed. Confirm on crates.io that a version exists before you write the version. The repository has no dev-dependencies: a dependency is not added even for a test.

The version of lindera needs the most care. The API of lindera and the order of the UniDic feature fields change between versions. When the order of the fields changes, the word origin and the inflected form take wrong values without an error. The kango ratio and the renyo count depend on those two fields, so the findings become wrong.

After you update lindera, run `LinderaMorphology::verify_schema`. The check analyzes a known sentence and confirms that the part of speech, the word origin, and the inflected form are read from the expected fields. When a field does not match, the check names the constant to fix and exits with an error, because exiting is safer than returning wrong values without an error.

## Tokenizer isolation

The behavior of the tokenizer changes between versions, so the dependency on the tokenizer is kept in one place. The code that depends on the version is only in `LinderaMorphology` in `crates/suikou-core/src/tokenizer.rs`, and every other module uses the tokenizer through the `Morphology` trait. The tests use `FakeMorphology`, so the tests run without the dictionary.

Keep this design when you add a metric. A metric that depends on lindera directly cannot be tested in a build without the dictionary. `ja.topic_shift_ratio`, for example, reads binding particles and noun phrases, but the metric uses only the parts of speech that the trait returns and does not touch a lindera type.

In a release build, loading the embedded dictionary takes 0.7 milliseconds, and analyzing one sentence after the load takes 9.6 microseconds. Use the following command to measure it.

```sh
cargo run --release --features lindera-unidic --example dict_load
```

## Metric input scope

The vocabulary metrics (MATTR, kanji ratio, kango ratio, demonstratives, and formal nouns) read `Document::body()`. The sentence-structure metrics (sentence length, commas, renyo, and te-form) read `Document::prose()`.

Do not limit a vocabulary metric to prose. Some models write most of the output as bullet lists, and for such a document a metric that reads only prose leaves out more than eighty percent of the text.

Topic shift reads paragraphs, not single sentences. The metric splits each paragraph returned by `Document::paragraphs()` into sentences and compares the topics of adjacent sentences.

## Preprocessing order

The order of the steps in `preprocess` in `markdown.rs` is fixed. When the step that removes backslash escapes moves later, sentence splitting stops working. The AWS doc_source corpus uses these escapes, and when the escapes are not removed the mean sentence length becomes three times as long or more. `tests/golden/input/en_escaped.md` fixes this behavior.

Each range that preprocessing removes is replaced with the same number of newlines. The position of a finding therefore matches the line number in the file that the user has open. When the line number does not match, the user cannot reach the place of the finding even if the measured value is correct. `suikou review` depends on the same property to resolve a comment placed in the browser to a position in the source.

## External processes

The CLI does not start textlint. The local rules are also implemented in Rust, and the golden tests confirm that the two implementations report the same number of findings.

`review` is the only command that starts an external process. To show changed text in red, `review` reads the source at the base revision from git. Without git, and for a document outside a repository, `review` leaves out the red text and keeps serving.

## Testing review

Position resolution and the diff are pure functions, and they are unit-tested without starting a server. The behavior of the server is tested in `crates/suikou-cli/tests/review.rs`, which starts the real binary and sends requests over `std::net`.

Each test starts the server with `--port 0`, so that the operating system chooses the port, and reads the port that the server prints. A test must not look for a free port and pass that port to the server: another test that runs in parallel can take the same port, and the test then talks to the wrong server.

The fixture is Zensical output. `tests/fixtures/zensical/` holds only the HTML and `sitemap.xml`, so the tests do not need Zensical to be installed. The `NOTICE.md` in the same directory states where the fixture came from and its license.

The script that runs in the page has no automated test, because such a test would bring a JavaScript runtime into the repository. A change to the page is confirmed by capturing the page with Playwright.

## Measuring rule firing rates

After you add a rule or change a threshold, measure the firing rate on the reference corpus.

```sh
cargo run --release --example structure_rate -- corpus/cache/pro_en en
cargo run --release --features lindera-unidic --example structure_rate -- corpus/cache/pro_ja ja
```

For Japanese, add `--features lindera-unidic`. The form of a chapter title needs the tokenizer, so a build without the dictionary leaves `structure/heading-form` out of the measurement.

The output of the CLI cannot be used to count all findings, because `suikou check` limits the number of positions that it prints for each rule. The example program above calls the rules directly and counts every finding. Record the measured values in the decision log.

The measurements of how sentences connect are under `research/coherence/`. The scripts there count relation words, comma usage, topic movement, and wordy forms. The Japanese scripts use fugashi, so install `fugashi` and `unidic-lite` in the Python environment first.

The scripts that compare the writing style of documents before and after a rewrite are under `research/neon/`. `python3 -I research/neon/measure_pair.py` compares the documents at commit 7d07fc5 with the same documents at its parent commit, and if you pass corpus directories as arguments, it also prints the interquartile ranges of the human and AI corpora. `python3 research/neon/revision_drift.py` measures how the style changed in each commit from 7d07fc5 onward. Both scripts read the git history, so the repository must contain commit 7d07fc5. Install `fugashi` and `unidic-lite` in the Python environment first. The results are recorded in D-113 and D-114 of the decision log.

The scripts that apply the same sequence of revisions under different conditions and compare the results are under `research/revision/`, where a condition is a combination of the wording of the revision request and the session that revises. `python3 research/revision/run.py <first folder> <output directory>` copies the first folder, which must contain `docs/hibari.md`, applies the revisions, and saves the document and the token counts of each step in an output directory, which must not exist beforehand. The script calls the `claude` command, so it consumes the usage of the Claude account that runs it. Build suikou in `target/release` with `cargo build --release --features lindera-unidic` before you run it. `python3 research/revision/grade.py <first folder> <output directory>` grades that output, and `python3 research/revision/test_grade.py` tests the counting used for grading. The results are recorded in D-114 of the decision log.

The reference corpus is not in the repository, because the sources of the corpus have different licenses. Fetch the corpus with `corpus/fetch.sh` before a measurement. `NOTICE.md` lists the sources.

To measure the rule for required sections, use a corpus in which each document declares its document type.

```sh
python research/structure/fetch_typed.py corpus/cache/typed 120
```

The script collects the Kubernetes pages for each `content_type:`. Map the collected documents to the document types of this tool with `[front_matter]` in `.suikou/structure.toml`, then run `check`. The settings file for this measurement is `research/structure/structure.toml`.

After you change a rule, compare the total number of characters in the report before and after the change. Build the version before the change with `git worktree`, run both versions on the same corpus, and compare the totals.

Use the Rust RFCs to test the `design` document type. The RFCs are the source of that document type, so this is the strictest test.

```sh
python research/structure/fetch_rfcs.py corpus/cache/rfcs 200
```

Use the published ADRs to test the `decision` document type. The settings file for this measurement is `research/structure/structure-adr.toml`.

```sh
python research/structure/fetch_adrs.py corpus/cache/adrs 200 12
```

## Golden tests

The golden tests keep the values of the Rust implementation equal to the values of the reference implementation.

`crates/suikou-core/tests/golden_rules.rs` compares the number of findings of each rule, and `golden_metrics.rs` compares the document metrics, with the expected values under `tests/golden/expected/`. The English cases run without the dictionary. The Japanese cases run only with `--features lindera-unidic`.

The comparison allows a tolerance, because lindera and fugashi are different tokenizers and the values do not match exactly. The following table shows the tolerance for each compared value. The word count and the sentence count depend on the tokenizer, so they are allowed a relative difference.

| Compared value | Tolerance |
|---|---|
| Ratio metric | Differs by 0.02 at most |
| Density per thousand characters | Differs by 0.5 at most |
| M rules | Must match exactly |
| Word count and sentence count | Differs by 1% at most |

When a value differs by more than the tolerance, decide each time which implementation is right, and record the reason in the decision record. The Python implementation is not always the right one.

## Evidence requirements for new rules

**Not adding a rule from intuition is the strictest rule in this repository.**

An assumption about writing style usually fails when the assumption is measured. In this project, measurement rejected many assumptions. The assumption that relation words make prose shorter, for example, showed no difference across 596 human documents. Research on translationese shows the same pattern.

To add a rule, give one of the following as evidence.

- Measurements of a human corpus and of AI output whose ranges do not overlap.
- A clause of a published style guide, with its source.

Beyond the evidence, check the firing rate on human documents. Topic shift was adopted because, at a threshold of 0.40, the metric fires on only 4.2% of human documents. A shortage of example words fires on 84.0% of human decision records, so that shortage did not become a rule and stays a prompt from the hook.

An error in the implementation can also produce a difference. The first implementation of topic shift counted the end of a conditional clause as a topic, and removing that false positive narrowed the difference between AI documents and human documents from 1.24 times to 1.16 times. Reading the sentences that fired is a step that cannot be left out.

The rejected metrics are recorded with the reason under `[rejected]` in `corpus/baselines.toml`. **Do not add a metric that is listed there.** The list includes the variation of sentence length, the loanword ratio, and English participial clauses and nominalization. Each of them is widely cited as a sign of AI writing, but the measurement showed that each overlaps with the range of human writing.

## Report size and token budget

The format of the report is limited in the following ways to keep the report small.

- The description of a rule is printed once for the rule, not once for each line.
- A rule prints at most `Report::MAX_POSITIONS_PER_RULE` positions.
- A metric that is inside its threshold is not printed.
- A document metric is printed as an instruction, not as a number.

These limits exist so that the check and the revision are not repeated layer by layer. Before you change the format of the report, confirm that the change keeps this purpose.
