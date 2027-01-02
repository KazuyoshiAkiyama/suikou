---
title: "Decisions"
doctype: "log"
---

This decision log records every design choice where viable alternatives existed, preventing subsequent readers from repeating completed investigations.

## D-01 Excluding document-wide metrics from textlint

Diagnostics in textlint attach to specific AST node positions, whereas metrics calculated across an entire document have no single node or line to reference. Most document-wide metrics detect scarcity—specifically scarce formal nouns, scarce demonstratives, and scarce simile markers—and an absence has no location in the source text. For example, a shortage of formal nouns characterizes the document as a whole rather than any individual line.

An early prototype registered these metrics as textlint rules attached to the Document node, which introduced an architectural flaw. Implementing them inside textlint confines analysis to JavaScript, where no tokenizer exposes word origin, preventing computation of the kango ratio. Discarding a validated metric for implementation convenience would invert the project's priorities.

Instead, the front-end CLI invokes textlint and merges textlint findings with its own document-level metrics. This front-end tool can also act directly as an MCP server, and a single combined report is easier for an agent to consume.

## D-02 Implementing production analysis in Rust and limiting Python to calibration

All metrics that passed validation can be written in pure Rust because lindera-unidic supplies every UniDic morphological feature, including word origin and inflected form.

Python was required only for participial clauses, nominalization, modifier stacking, and dependency distance, and empirical testing rejected all four. Metrics requiring deeper syntactic parsing proved increasingly sensitive to experimental setup, and their previously reported effect sizes failed to reproduce.

Work is therefore divided into two tiers: Python is reserved for exploratory search and threshold calibration, while Rust implements finalized metrics. A metric moves into Rust only after Python experiments confirm its validity.

Because Claude Code hooks execute the linter on every Write and Edit action, process startup latency dominates execution cost. Loading spaCy takes two to five seconds, ruling Python out of the production runtime.

## D-03 Processing Markdown line by line instead of using a parser

The reference implementation under `research/` scans text line by line, so matching its golden outputs requires using the same approach. Avoiding a Markdown parser library also reduces dependencies and prevents unexpected behavioral changes across library versions.

## D-04 Isolating the tokenizer behind a trait

Both the lindera API and the positional order of UniDic feature fields change across releases. Encapsulating all version-dependent code inside a single struct limits the affected code to a few dozen lines.

Excluding lindera from default Cargo features also enables running unit tests for rules and metrics without downloading a dictionary, accelerating local verification.

## D-05 Verifying UniDic feature order at startup

Pinning a dependency version does not prevent silent misbehavior after an upgrade. If the UniDic feature order shifts, the code reads word origin and inflected form from wrong indices and returns incorrect values without raising an error.

Both the kango ratio and the renyo count depend on those two fields, so silent misreads invalidate the resulting findings. Analyzing a known probe word at startup and terminating on any mismatch is preferable to producing erroneous diagnostics.

## D-06 Sharing one threshold table across plain and polite registers

Experiments across two models tested whether plain and polite registers shift metric values. The direction of change disagreed between models, revealing no consistent pattern; inter-model variance outweighs any register effect.

Register detection remains solely to govern register-specific rules such as noun-stopped sentences. Maintaining a second threshold table is unnecessary.

## D-07 Assigning info severity to formal nouns and kango ratio

Both formal nouns and the kango ratio vary substantially across document genres. Formal nouns approach the threshold in procedural documentation, whereas the kango ratio approaches native human values in explanatory prose and also varies by technical domain.

Because the Japanese human corpus consists mostly of expository books and lacks procedural texts, both metrics remain at info severity until genre-specific baselines exist. Once those baselines are established, both metrics will be raised to warning.

## D-08 Treating external effect sizes as non-transferable across tasks

Prior literature reported English participial clauses at 5.3 times the human rate, suggesting a threshold of nine to ten. Direct measurement instead overlapped with the human distribution, making the metric unusable, and nominalization behaved identically.

Experimental design accounts for this mismatch. The earlier study provided a human passage and requested a continuation in the same register, whereas this project prompted models to draft complete documents.

Published studies remain useful sources of candidate hypotheses, but their effect sizes do not transfer across task types.

## D-09 Setting maintainability standards above the human average

Among the evaluated human corpora, only the AWS S3 user guide consistently writes proper list lead-ins, whereas incomplete lead-ins predominate in the Linux kernel documentation. Matching the human average would nullify the maintainability layer.

This layer does not aim to strip AI writing traits. Its purpose is to produce documentation of higher structural quality than typical human-authored text.

## D-10 Dividing constraints between prompt instructions and linting

Comparing generations with and without a formatting prompt showed that explicit instructions eliminated formatting errors completely while leaving vocabulary and sentence structure unaffected.

A matching experiment with maintainability instructions showed that structural rules held completely under a short prompt, while time-dependent words reached zero only under a detailed prompt. Stating item counts, numbering headings, and manually numbering list items never occurred even without instructions.

Accordingly, `brief` includes only rules that prompting reliably enforces. Including ineffective instructions wastes tokens and risks over-correction.

As a secondary benefit, maintainability instructions alone improved quantitative document metrics. Requiring complete list lead-ins generated additional prose, moving both the prose ratio and the list ratio toward the human range.

## D-11 Generating the term list from project documents instead of shipping one

Distinguishing active figurative metaphors from conventionalized terminology is the hardest problem in the metaphor layer. Terms such as cache and handshake are established technical vocabulary rather than metaphors. Similarly, stating that a buffer behaves like a waiting room explicitly marks the comparison, whereas calling a buffer a waiting room leaves the figurative comparison unmarked.

Furthermore, once specific words gain notoriety as AI indicators, their frequency drops rapidly; terms publicized early in 2024 declined immediately afterward. Any static shipped word list loses accuracy over time.

Building the term list directly from a project's own documents avoids this obsolescence. Beyond accommodating vocabulary differences across projects, local generation provides the structural solution to outdated word lists.

## D-12 Correcting the kango ratio test expectation

The `kango_ratio_counts_only_content_words` test failed on the input 設定を変更すること because the implementation returned 0.5 while the test asserted a value greater than 0.5.

Although `TASKS.md` instructs fixing the implementation when a test fails, this case is an exception. The test comment counted three content words—設定, 変更, and こと—but the `FakeMorphology` specification also registers する as a verb, resulting in four content words. Because the metric specification includes every content word with origin 和, 漢, 外, or 混 in the denominator, する counts as well, making 2/4 the exact value required by the specification. Changing the implementation to pass the test would violate that specification.

Updating the expected value to exactly 0.5 preserves the test's actual purpose of verifying that particles are excluded from the denominator. Including the particle を in the denominator would yield 0.4, keeping both cases clearly distinguishable.

Implementation code is corrected when it diverges from the specification; test expectations are corrected when they diverge instead.

## D-13 Reporting every occurrence for M2 and M6

The reference implementation counts every match on a line, whereas the Rust implementation initially emitted at most one finding per block. On `tests/golden/input/en_maintainability.md`, where a single line contains two listed words, the reference returned 2 while Rust returned 1.

Per-occurrence counting was adopted to satisfy a core project constraint. When a linter reports only one of two violations on a line, editing the document to resolve that single report causes `check --quiet` to fail again on the remaining violation, defeating the goal of avoiding iterative fix-and-recheck cycles.

The previously unused `column` field on `Position` indicates that per-occurrence reporting was the original intent. Recording a column number for each match distinguishes multiple findings on the same line.

Rule M7 anchors to line endings and can trigger at most once per line, so this change does not affect it.

## D-14 Comparing word and sentence counts using relative error

The comparison policy allowed an absolute tolerance of 0.02 for ratios, 0.5 for densities, and exact equality for M rules, none of which suited word counts.

On `en_prose.md`, the reference reported 445 words while Rust reported 444. The difference stems from `trade-off`: spaCy splits it into three tokens and discards punctuation to yield two words, whereas whitespace splitting yields one word. The file contains exactly one hyphenated compound, accounting for the entire discrepancy.

This gap reflects different tokenizer definitions rather than an implementation error, and enforcing exact equality would require incompatible definitions to produce identical counts. A relative error tolerance of one percent detects systematic drift while accommodating minor tokenization differences.

## D-15 Reconciling formal noun scope between specification and reference implementation

The metric specification defines vocabulary metrics—including formal nouns—over prose combined with list-item bodies, and the Rust implementation follows that specification.

By contrast, the reference script `research/jametrics.py` reports demonstratives for both prose alone and prose plus list items, but reports formal nouns over prose alone.

On `tests/golden/input/ja_maintainability.md`, prose-only calculation yields 14.98 while prose plus list items yields 15.77. The 0.79 difference exceeds the 0.5 tolerance allowed for densities.

The Rust implementation must remain unchanged for the reason given in the specification: some models place nearly all content inside bullet lists, so restricting measurement to prose discards more than eighty percent of their text.

The discrepancy belongs to the calibrated threshold instead. Both the human range of 11.095 to 11.163 and the D5 threshold of 8.5 were derived under the prose-only definition. Including list items increases the computed value, causing D5 to trigger less readily than during calibration, which further supports the D-07 decision to keep D5 at info severity.

This discrepancy remains open pending recalibration. Recalibrating requires adding the prose-plus-list calculation to `research/jametrics.py` and re-evaluating the corpus.

## D-16 Shipping a single binary with an embedded dictionary

Evaluating distribution formats began by measuring artifact sizes with and without the dictionary.

| Artifact | Size |
|---|---|
| Binary with embedded dictionary | 191 MB |
| Binary with embedded dictionary (xz-compressed) | 26 MB |
| Binary without dictionary | 1.1 MB |

Running `strip` produces no meaningful size reduction because dictionary data, rather than debug symbols, accounts for nearly the entire file.

Storing the dictionary externally and fetching it on first run is feasible; lindera 6.0.0 offers `load_dictionary_from_path`, which reads directly without copying. Embedding was chosen nonetheless because reliability is critical for a tool invoked from hooks on every Write and Edit, where each added failure mode lowers dependability.

An external dictionary introduces three failure modes: missing, corrupted, or version-mismatched files. For example, an upgrade that swaps the dictionary causes the binary to read features from wrong positions; even when self-checks detect the mismatch, the user cannot proceed. Requiring no network access after installation is better suited to hook execution.

Distribution uses one archive per operating system. Combining all platforms into a single archive reaches 78 MB compressed and forces every user to download binaries for unused platforms.

Release targets are x86_64 Linux on musl, Apple Silicon macOS, and x86_64 Windows. Building Linux binaries against musl eliminates glibc version dependencies, preventing hook failures on older distributions or inside containers. Intel Mac and ARM Linux are excluded, and users on those platforms build from source.

## D-17 Keeping the dictionary Cargo feature disabled by default

Although `suikou-cli` gained the `lindera-unidic` feature, that feature remains disabled by default. Enabling it by default would include the dictionary in `cargo test --all`, contradicting the D-04 requirement that core logic remain testable without a dictionary.

Instead, the release workflow enables the feature explicitly and executes the binary to confirm dictionary availability before packaging, while a dictionary-free build fails immediately inside `morphology::load` whenever Japanese analysis is requested.

Silently returning empty tokenization output is unacceptable. Empty tokenization reduces the kango ratio, renyo count, and formal noun count to zero, and because zero is below the thresholds, an inconsistent mix of triggered and untriggered rules can falsely report a clean document.

Output from `suikou --version` distinguishes builds with and without the dictionary so users can identify their binary when investigating why Japanese text went unanalyzed.

## D-18 Verifying release artifacts by running dictionary analysis

Testing the release workflow locally under `act` exposed a packaging defect: the produced binary was 1.2 MB while `--version` reported an embedded dictionary, which was impossible given the 191 MB dictionary size.

Dead-code elimination caused the omission. Because every subcommand still executed `todo!()`, no reachable path called `morphology::load`, allowing the linker to discard the embedded dictionary. Adding a reachable call site increased the binary to 191.5 MB and produced real morphological analysis.

The smoke test was also inadequate. Because `--version` branches at compile time via `#[cfg]`, it confirms only that the feature flag was enabled, not that the dictionary actually exists in the linked artifact, allowing a dictionary-free binary to pass.

A `selftest` subcommand loads the dictionary and analyzes a test sentence. Verifying actual artifact behavior rather than build settings follows the same principle as verifying feature order at startup.

Giving `morphology::load` an active caller also allowed removing the dead-code suppression in `crates/suikou-cli/src/morphology.rs`. Users additionally gain a direct command to confirm that their binary matches its reported capabilities.

## D-19 Preserving original line numbers across preprocessing

Running `suikou check` against this repository's own documentation revealed that reported line numbers pointed four lines above the actual text, matching the exact four-line length of the stripped front matter.

Preprocessing deleted front matter and fenced code blocks completely, shifting every subsequent line upward and breaking alignment with the original file.

Preprocessing therefore preserves the exact line count by replacing each removed block with the same number of empty lines. Because blank lines are excluded from counting, non-empty line counts and the list ratio remain unchanged.

Linter diagnostics must reference exact line numbers in the user's source file; accurate findings reported at shifted positions cannot be used effectively.

## D-20 Building documentation as an English-default Hugo site

> D-60 supersedes this decision. The generator is Zensical, the canonical language is Japanese, and the cover page is the entry to each language. The rule against external themes no longer applies, since the theme ships with the generator.

Documentation files moved from the top level of `docs/` into `docs/content/{en,ja}/`, with English set as the default language.

Rather than importing an external theme, minimal layouts are maintained directly in the repository. Keeping layouts internal minimizes dependencies and extends the project's version-pinning policy to documentation.

Maintaining a single canonical source per page also prevents content duplication between the repository and the published site.

## D-21 Controlling brief detail via a CLI flag rather than a profile field

Although the design document outlines storing brief verbosity inside a profile, the implementation omits that option and controls detail exclusively through `--detail concise|balanced|detailed`.

The Profile struct is dedicated to holding metric thresholds. Adding a brief-formatting field would assign the struct two unrelated responsibilities: calibrated threshold values and an output-format selector. Combining both kinds of data would make the scope modified by `suikou baseline` ambiguous, so Profile remains restricted to thresholds.

The CLI flag also expanded to a third level beyond the initial sketch. TASKS.md originally proposed concise and detailed, and the implementation added balanced as an intermediate tier once structural rules proved expressible in single sentences while time-dependent words still required a complete list every time. Concise abbreviates that list-plus-sentences format further, whereas detailed adds the rationale behind each rule.

Profile-based detail configuration remains an open question. Moving detail selection into profiles is deferred until a concrete demand for per-project defaults appears.

## D-22 Computing baseline thresholds with the Tukey outlier fence

Implementing `suikou baseline` required a method for selecting threshold values without AI reference data. Although `docs/content/en/design.md` sets each threshold between the upper bound of the human range and the lower bound of the AI range—such as 0.60 for `ja.mattr100`—baseline calibration inspects only a human corpus and has no visibility into the AI range.

Calibration therefore derives a boundary strictly from the human distribution by identifying what that distribution treats as an outlier.

The boundary uses the Tukey outlier fence: the interquartile range equals the difference between the third and first quartiles, and the fence is placed `FENCE_K` times that range beyond the nearer quartile. The coefficient 1.5 comes from Tukey's standard outlier definition and offers a stronger statistical justification than an arbitrary margin invented for this project. A looser coefficient of 3.0 defines Tukey's "far out" threshold, which this project avoids because the small sample counts typical of baseline runs would place that fence too far away to be meaningful.

Quartiles are computed via the hinge method: split the sorted samples at the median into two halves and take each half's median as Q1 and Q3, excluding the middle element from both halves when the sample count is odd. Although linear-interpolation percentiles also exist, the hinge method is simple enough to verify manually in unit tests.

Any metric with fewer than four samples remains uncalibrated. With three samples or fewer, one half contains only a single value, causing the interquartile range to reflect that lone element rather than distribution spread. Substituting zero or a placeholder would conceal missing evidence from profile readers, so uncalibrated metrics are omitted from the output and the reason is printed to standard error.

The initial implementation contained a defect for below-direction metrics, which are ratios or per-thousand counts and are non-negative by definition. When samples cluster tightly, Q1 - 1.5*IQR can become negative. Calibrating on this project's own Japanese documentation (`docs/content/ja/*.md`, `README.ja.md`, `CLAUDE.md`, `TASKS.md`) produced fences of -4.96 for `ja.demonstrative_per_1k` and -4.98 for `ja.keishiki_meishi_per_1k`. Because a non-negative metric can never satisfy the below check (`value < threshold`) against a negative threshold, the rule never triggers. The output still parses as valid TOML, so `suikou check` reports zero findings—an outcome easily mistaken for a valid calibration.

Clamping negative fences to zero does not fix the defect. Because ratios and densities cannot be negative, a threshold of zero still requires a value strictly less than zero and remains unreachable, replacing one unreachable threshold with another. Instead, calibration treats any below-direction fence at or below zero as a failure, matching the insufficient-sample behavior by omitting the metric from output and logging the reason to standard error.

Above-direction metrics do not receive parallel treatment. Whereas all metrics share zero as a lower bound, their upper bounds differ: ratios have a maximum of 1, while per-thousand counts have no fixed upper limit. Adding per-metric upper bounds would introduce metric-specific logic into otherwise generic calibration code, so boundary rejection remains limited to the below direction.

Baseline calibration preserves `guidance`, `direction`, and `severity` unchanged from the bundled oss profile. Regenerating that metadata on every run would leave baseline output outdated whenever oss.toml changes, so calibration modifies only `value`.

Because licensing excludes the corpus downloaded by `corpus/fetch.sh` from the repository, reproducing `corpus/baselines.toml` and confirming the order of magnitude of the bundled profiles remain unverified. Documents under `tests/golden/input/` cannot substitute because no metric there meets the four-sample minimum. TASKS.md records this verification as open until `suikou baseline` is run against a full human corpus and compared with `corpus/baselines.toml`.

End-to-end behavior has been confirmed for a below-direction threshold that survives calibration. Calibrating against the Japanese documents listed above retained `ja.prose_ratio` with a fence of 0.69, and running `suikou check --profile` with that profile triggered the rule on a document dominated by bullet lists while remaining silent on a prose-only document, both verified against actual command output.
## D-23 Implementation trade-offs in the textlint preset

Implementing `packages/textlint-rule-preset-tech-maintainability` (T7) involved multiple independent design choices. Each decision is documented separately below so that the reasoning for one does not mix with another.

**Standard textlint configuration cannot display `maint/` as the rule prefix.** The task specification requested rule IDs matching the Rust implementation, such as `maint/list-lead-in`. Inspecting textlint's preset loader revealed that the printed rule prefix derives from the configuration key in `.textlintrc` after removing its leading `preset-` segment. Enabling the package in the standard way via `"preset-tech-maintainability": true` therefore outputs all findings with the `tech-maintainability/` prefix. Because a configuration key must begin with `preset-` for textlint to treat it as a preset, and that same `preset-` segment is unconditionally removed before forming the prefix, standard loading provides no way to produce `maint/`.

Each individual rule name following the prefix, such as `list-lead-in`, matches the Rust side as required. Only the prefix adheres to textlint's loader convention; altering it would require renaming the package to something like `textlint-rule-preset-maint`, creating a mismatch with its directory name and causing greater confusion than the prefix difference itself. Keeping the package name aligned with its directory is preferable, and the README explicitly notes that findings print under `tech-maintainability/`. Golden-parity tests avoid this loader limitation altogether by invoking `@textlint/kernel` directly and manually registering every rule under `maint/`.

**Rules match against the raw Markdown source instead of the textlint AST.** textlint parses Markdown into structural nodes like paragraphs and headings, merging a soft-wrapped paragraph across multiple lines into a single Paragraph node. By contrast, `markdown.rs` generates one block per line and keeps soft-wrapped continuation lines distinct. This difference appears on lines 14 and 15 of `en_maintainability.md`, where a single sentence spans two lines: evaluating joined node text would allow a regular expression to match across words that the Rust analyzer never combines.

Matching against textlint's Paragraph node text was weighed against porting the line-oriented block builder to JavaScript and using textlint solely to supply the raw source text. Although the AST approach resembles a conventional textlint rule more closely, finding counts diverge whenever node granularity disagrees with line granularity. The implementation therefore uses the ported block builder: `src/lib/blocks.js` reproduces the block builder and regular expressions from `markdown.rs`, and every rule retrieves the raw file content via `context.getSource(node)` and runs it through this local builder before checking any rule. textlint handles file reading, configuration handling, and finding output without parsing document structure for the rules.

As a trade-off, reported line and column coordinates are calculated on the preprocessed string rather than the original file. Coordinates can diverge from the raw source wherever escape sequences were decoded or inline markup was removed. To compensate, `src/lib/position.js` scans the target line from left to right for the matched text and estimates the corresponding character position in the raw source. This approximation ensures that findings are never discarded rather than guaranteeing exact column numbers; parity checks against `tests/golden/` compare finding counts only and do not evaluate position accuracy.

**IPADIC merges UniDic's four taigen categories into a single part of speech.** For Japanese, M1 and M5 check whether the final token of a line or list item is a taigen, meaning a nominal word capable of ending a sentence independently. suikou-core relies on UniDic and classifies a token as taigen when its top-level part of speech is noun, suffix, pronoun, or adjectival noun stem. kuromojin, the standard morphological analyzer for textlint, uses IPADIC, which lacks that four-way division at the top level.

Direct inspection of kuromojin 3.0.1 confirmed that words UniDic tags as suffix, pronoun, or adjectival noun stem all appear in IPADIC with noun as the top-level part of speech and pronoun, suffix, or adjectival-noun stem as the subcategory. Specifically, "これ" (this) returns noun/pronoun and "静か" (quiet) returns noun/adjectival-noun-stem. Under IPADIC, UniDic's four-way check therefore reduces to testing whether the top-level part of speech is noun, which forms the basis of `isTaigen` in `src/lib/morphology-ja.js`.

Checking whether a verb or auxiliary ends in the ren'youkei required equivalent verification. UniDic appends subtypes such as "連用形-一般", whereas IPADIC reports the bare string "連用形" without a subtype, as verified on "使い" and "し". Consequently, the Rust check `cform.startsWith("連用形")` ports over unchanged.

**Diagnostic messages match the document language, whereas the Rust analyzer outputs Japanese only.** In suikou-core, `finding()` returns Japanese text even when analyzing English files, as verified by running `suikou check` on `en_maintainability.md`.

Users of the textlint preset who write exclusively in English cannot act on Japanese diagnostics. While the detection logic and regular expressions remain identical to the Rust implementation, the preset selects either a Japanese or English message from `src/lib/messages.js` according to the detected document language. Because golden-test parity evaluates finding counts without comparing message strings, this difference does not affect the parity requirement.

**The test suite uses `node:test` directly instead of textlint-tester.** textlint-tester expects Mocha's global `describe` and `it` functions; when those globals are missing, its fallback invokes the test callback without awaiting its result. Because that fallback ignores the Promise returned by each test case, running under `node --test` allowed assertions to report success before the asynchronous lint run finished.

Between adding Mocha as a dependency to retain textlint-tester and building a minimal wrapper over `@textlint/kernel`, the zero-dependency option was chosen. `test/support/lint.js` wraps the kernel concisely, registers all rules under the `maint/` prefix, and awaits results directly, integrating with `node --test`'s native async test functions without an adapter.

**Overlap with `no-ai-colon-continuation` from `@textlint-ja/textlint-rule-preset-ai-writing` remains unsuppressed.** That rule likewise relies on kuromojin to detect whether text preceding a colon ends with a predicate, overlapping with the Japanese check in M1.

The rules serve different purposes: that rule flags a stylistic pattern typical of AI-generated prose, whereas M1 detects list lead-ins that break structurally when items are added or removed. Both rules may still report on the same line, and no suppression mechanism links them. Users who enable both presets are aware of both and can decide which diagnostic applies to their document, whereas automatically hiding one would remove useful information. The README documents this overlap instead.

## D-24 Term extraction segments words by structure rather than part of speech alone

Japanese forms compound nouns from adjacent nouns. Because UniDic assigns bound suffixes such as 素 and 性 a separate part-of-speech tag distinct from noun, collecting nouns alone split 形態素解析 into 形態 and 解析 and truncated 保守性 to 保守. Running extraction against this repository's own documentation revealed these splits.

Including the suffix tag alongside the noun tag resolves those splits, but it also permits counters such as つ to start a standalone compound. UniDic provides no finer tag separating counters from derivational suffixes, making a counter exclusion list impractical. Instead, the extractor enforces a structural constraint: a suffix may extend a sequence only when a noun already precedes it, so a suffix separated by a numeral—such as つ in 3つ—never initiates a term on its own.

UniDic records whitespace only as a token boundary rather than emitting a token for the space itself. Concatenating adjacent Latin-script tokens without whitespace produces words absent from the source text; running extraction on `design.md` merged several occurrences of Linux kernel into Linuxkernel. The assembler therefore inserts a space between adjacent Latin-script tokens while omitting spaces between a Latin-script token and a Japanese token, such as 仕様 attached to API, matching standard Japanese orthography.

To filter out generic words, the extractor reuses `KEISHIKI_MEISHI` from `metrics/ja.rs` rather than maintaining a separate stoplist. If a generic word enters the glossary, the only consequence is that it loses its exclusion from the metaphor check, which carries a minor cost. Omitting a legitimate domain term is more harmful, so the design favors retention.

Testing extraction on this repository's documentation exposed another problem: single-character words occupied most of the top of the word list. Out of 395 extracted words, 54 consisted of one character, and the top twenty entries included 文 (50), 形 (49), 語 (48), 指示 (43), 値 (36), 地 (28), 数 (27), 版 (22), 行 (22), and 層 (20). Here, 地 is the remainder after の split 地の文 into two tokens, while the others are ordinary Japanese words that occur frequently across general writing rather than identifying any specific domain.

Manually listing words to exclude was rejected because curating such a list relies on guesswork. Instead, the filter applies a structural rule based on assembled word length, discarding any candidate that is one character long. Removing single-character candidates is standard in Japanese term extraction because multi-character terms convey specific meaning, whereas single-character words are minimal units with broad senses that rarely identify a domain. A two-character word formed from a single token, such as 文書, passes unaffected. After applying this length filter, the top extracted terms for this repository's documentation became 指示, 規則, 指標, 人間, 文書, 日本語, 指摘, 閾値, 辞書, and 実装, with zero single-character entries.

English extraction operates without a part-of-speech tagger or sentence splitter. It identifies candidates from all-uppercase words, capitalized words appearing mid-sentence, and inline code consisting of a bare identifier. Table rows are skipped during scanning because table cells do not form sentences, preventing sentence-initial detection from triggering and allowing repeated column labels to exceed the occurrence threshold; testing on this repository's English documentation showed table cell values entering the glossary in this way.

Headings beginning with an identifier present a similar edge case. In this document's own heading, D-04, The tokenizer hides behind a trait, treating D-04 as the initial word made the following word The appear mid-sentence. The fix maintains sentence-initial status across consecutive all-uppercase words at the start of a text segment.

Headings containing two adjacent identifier-like words introduce an additional edge case. In this document's heading D-13, M2 and M6 count every occurrence, the absence of punctuation between D-13 and M2 merges them into a single token, D-13 M2, costing M2 that occurrence and potentially reducing its count below the occurrence threshold. Because omitting a valid term is less harmful than fabricating a word absent from the source, this behavior remains a documented limitation. Fixing it would require a rule deciding when to merge adjacent identifier-like words, and no rule has been found that separates such heading prefixes without breaking multi-token product names like AWS S3.

The default minimum occurrence threshold is two. A word appearing once cannot be distinguished from incidental phrasing, and terminology consistency checks require a word to occur more than once. This default follows from those two requirements rather than from empirical measurement.

## D-25 Hand-written JSON-RPC for MCP and omission of a daemon

T9 required decisions on MCP server implementation and daemon support.

**The MCP server relies solely on `serde_json`.** The alternatives were adding a dedicated crate such as `rmcp` or implementing `initialize`, `tools/list`, and `tools/call` manually.

The server handles only those three methods and does not use resources, prompts, or server-initiated notifications. Adding a dedicated crate would introduce a versioned dependency for unused features, conflicting with this repository's policy of pinning exact versions with `=` and rerunning `verify_schema` on every update. Because both crates already depend on `serde_json`, implementing the protocol directly adds zero dependencies. In addition, the stdio transport consists of one JSON-RPC message per line, making a hand-written transport straightforward and low-risk. The server resides in `crates/suikou-cli/src/mcp.rs` and delegates exclusively to `check::analyze` and `brief::run`, keeping CLI and MCP evaluation unified.

**No daemon is implemented.** The original rationale for a daemon was paying the dictionary load cost only once. Measurements in T2 recorded 0.68-0.70 ms in release builds, contradicting that rationale, and TASKS.md required benchmarking process startup itself before finalizing the decision. In the benchmark, a release build (`--features
lindera-unidic`) ran `suikou check` on a short document fifty times to record wall-clock duration per invocation,
alongside fifty runs of `suikou --version` as a baseline. The table below reports the measurements collected on WSL2.

| Command | Mean duration | Max duration |
|---|---|---|
| `suikou --version` | about 1.5-1.6 ms | about 1.9-2.4 ms |
| `suikou check` (dictionary loaded, short document) | about 3.7-3.9 ms | about 4.3-4.7 ms |

Because `suikou --version` never loads the dictionary, its runtime measures process startup alone: reading the roughly 200 MB binary, linking it, and parsing command-line arguments. The extra time in `suikou check` amounts to a couple of milliseconds, covering dictionary loading (0.7 ms) plus analysis of a short document. Both figures are negligible compared with the multi-second duration of an LLM turn, which is the context where hooks execute on Write and Edit actions. Running a daemon would introduce operational complexity—managing sockets or named pipes, detecting file modifications, and serializing concurrent requests—for latency savings too small to justify it.

The `suikou daemon` subcommand remains available and prints these measurements together with this decision rather than performing work. Keeping the subcommand instead of deleting it ensures that anyone who invokes it directly sees why no daemon runs.

## D-26 Detecting off-register native words by reference corpus comparison

When translating English into Japanese, generative models sometimes substitute a native Japanese word for a Sino-Japanese equivalent—rendering 確認する as 確かめる or 必要である as 要る. This phrasing feels overly casual for technical documentation and slows reading speed.

Rather than building a fixed substitution table of word pairs—which would require enumerating stylistic differences across every technical domain—the rule establishes register expectations by comparing word frequencies against a corpus of professional Japanese translations.

Corpus counts support this design. Within Kubernetes alone, 使う occurs 320 times in the Sonnet translation versus 33 times in the professional translation, which would seem to justify rewriting 使う to 使用. Expanding the corpus to include Kubernetes, MDN, and Vue yields 461 occurrences of 使う in professional translations. Other candidate pairs—次 versus 以下, 仕組み versus メカニズム, and 既定 versus デフォルト—failed for the same reason; MDN uses 既定, demonstrating that lexical conventions vary by domain.

Findings are evaluated using Dunning's (1993) log-likelihood ratio to test statistical significance and Hardie's (2014) Log Ratio to measure effect size. Combining these two statistics is necessary because on a corpus of this scale, a slight increase in an ordinary word's frequency can reach statistical significance on its own.

The minimum Log Ratio threshold was selected empirically by comparing twelve held-out professional pages against this repository's Japanese documentation. A threshold of 4 flagged 9 words across the professional pages, a threshold of 6 flagged 1 word, and a threshold of 7 flagged none. Because the design treats any warning on human-written professional text as a false positive, the threshold is set where professional pages produce zero warnings, accepting missed detections as a trade-off.

Constructing the reference corpus enforces additional criteria. Tutorials are excluded because the Rust Book translation contains 確かめる 36 times, which would improperly admit it into the reference; this aligns with measured evidence that document genre affects metrics more strongly than register. Furthermore, a word must occur in at least two domains to qualify, because terms restricted to a single domain reflect domain-specific vocabulary rather than general technical usage.

Project-specific allowances are configured in `.suikou/register-allow.toml`. Since the web-documentation reference corpus contains limited vocabulary for measurement and arithmetic, individual projects supply those missing terms locally—the same pattern used in D-11, where the glossary is derived from the project's own documents.

## D-27 Revising the guidance for the kango ratio

D7 previously advised writers to replace kango with native Japanese verbs. Empirical measurements contradict that advice.

The table below compares content-word origin proportions between professional translations and this repository.

| | Native | Sino-Japanese | Loanword | Mixed |
|---|---|---|---|---|
| Professional translation | 0.384 | 0.329 | 0.280 | 0.007 |
| This repository | 0.470 | 0.463 | 0.050 | 0.017 |

Professional translators do not reduce the kango ratio by substituting native verbs. Instead, they rely on established loanwords, and their share of native words is actually lower than in this repository. The revised guidance therefore directs writers to adopt established loanwords and avoid combining consecutive kango nouns.

The previous advice caused tangible harm. Applying it during a rewrite converted 検証 into 確かめ, 制約 into 縛り, and 抽出 into 取り出し, degrading the document register. The rule introduced in D-26 exists specifically to detect that register degradation.

Reducing a metric to zero is not an objective. D7 uses the info severity level to indicate advisory status, and enforcing it as a pass-fail check was the initial error. Documents in this repository must clear all errors and warnings, whereas info-level diagnostics serve strictly as advice.

## D-28 Failure of the register rule to generalize to English

Attempts to adapt the D-26 method to English failed, so no English register rule ships.

The first experiment compared target documents against an English reference corpus. A frequency table built from 652 pages and 510,000 words of English Kubernetes, MDN, and Vue documentation was evaluated with the same statistical tests. Even with the threshold raised to 9, fourteen held-out professional English pages still produced 20 findings. Top-ranked words on both sides consisted of domain terminology: portworx, cinder, and ebs in the professional sample, and prose, corpus, and metric in this repository. Filtering to words occurring across all three domains still left topic-specific vocabulary such as operations rather than register indicators.

This failure results from differences in lexical structure. In Japanese, filtering for native word origin removes domain terminology almost automatically because technical vocabulary is predominantly Sino-Japanese or borrowed as loanwords. English provides no equivalent etymological division: any text on a given subject uses its topic vocabulary much more frequently than a general corpus does, so frequency counts alone cannot distinguish topic vocabulary from register.

The second experiment controlled for topic by having the model translate professional Japanese translations back into English and comparing the output against the original English across 36 pages and 30,000 words per side. Zero words reached statistical significance: against a critical value of 15.13, the highest values were your at 13.2 and will at 11.1, and the original human text uses both more often than the model output does, opposite to the target pattern. Under the equivalent Japanese setup, 使う occurred 320 times versus 33, yielding a log-likelihood ratio of 320.

This negative outcome across two separate experiments parallels D-08. Just as effect sizes do not transfer across tasks, a detection method validated in one language does not automatically transfer to another language.

These experiments tested lexical choice only. MATTR, the prose ratio, and simile markers evaluate separate properties and remain in place.

Both experiments are reproducible under `research/lexshift/`, where `build_reference_en.py` constructs the English frequency table and `translate_back.sh` generates the back-translations. Retaining the negative results prevents anyone from repeating these experiments.

## D-29 Preferring katakana loanwords over Sino-Japanese equivalents via corpus counts

D-26 rejected a fixed word-pair table because usage conventions vary across domains. That position is revised specifically for pairs consisting of a Sino-Japanese word and a katakana loanword: a single counter-example no longer disqualifies a pair, and the form favored across the combined domains takes precedence.

Several automated methods for discovering synonym pairs were evaluated and discarded. Pivoting through an English term to link co-occurring words within aligned paragraphs identifies collocations rather than synonyms, generating pairs such as 永続 with ボリューム and 番号 with ポート. Lift and the Dice coefficient produced the same failure mode. Lexical substitution involves alternation rather than co-occurrence, and the paragraph level is too coarse a unit to detect it.

Candidate proposal and empirical selection were therefore decoupled: a human lists candidate pairs and corpus measurements decide which ones pass, following the workflow established in D-26. Out of 97 candidates, 53 passed.

To be retained, the katakana loanword must occur at least two to one relative to the Sino-Japanese word, the combined pair must reach twenty occurrences, and the Sino-Japanese form must stay at or below sixty occurrences. Every pair in the table satisfies all three criteria.

The upper limit of sixty excludes polysemous words. Corpus counts show professional translators using 対象, 対応, 状態, and 場合 heavily, often in senses distinct from the corresponding loanword. For example, this repository uses 対象 to refer to the scope a metric covers rather than an object. Limiting the table to Sino-Japanese words that appear infrequently in professional text preserves the reliability of each pair.

Any target word immediately preceded by a noun is skipped as part of a compound, preventing erroneous rewrites of 版 inside 英語版 or 第3版.

Projects can exempt words used in a distinct sense via `.suikou/register-allow.toml`. This repository exempts 記録, 一覧, 比率, 経路, 分岐, and 実体; here, 比率 denotes a ratio such as the kango ratio rather than a rate.
## D-30 Enforce document structure and plan outlines before drafting

Sentence-level checks cannot repair a structurally flawed document. A missing section, a broken logical sequence, or a paragraph carrying three distinct claims cannot be identified by reading one sentence at a time.

Structural rules apply equally to English and Japanese. Required sections, section sequence, and paragraph scope belong to the organization of an argument rather than to the vocabulary of a specific language. Corpus statistics confirm this consistency: paragraphs containing seven or more sentences occur at 0.27 percent in professional English and 0.59 percent in professional Japanese. Unlike D-28, where a register check failed to transfer across languages, structural patterns hold in both.

Every doctype and its mandatory sections derive from published external standards rather than ad-hoc invention. RFC 7322 specifies mandatory sections in a recommended sequence, while individual doctypes draw from the Rust RFC template, the Kubernetes Enhancement Proposal, Michael Nygard's Architecture Decision Record, and Diátaxis. The maximum paragraph length of six sentences comes from the Google developer documentation style guide, preserving the rule against arbitrary, ungrounded checks.

Only omitting a required section produces an error; out-of-order sections, overly long paragraphs, and empty sections produce warnings. Without a required section, a document fails to answer the primary question readers bring to it, whereas section sequence and paragraph length guide presentation rather than acting as absolute prohibitions.

Heading matching inspects only the highest heading level in the document body. An initial level-one heading functions as the document title rather than a section and is excluded. Inspecting deeper heading levels allows a subheading inside one section to falsely match another section and distort the order check, an error previously encountered in this repository's English design document.

Only the first section can be satisfied by an opening paragraph without an explicit heading. Both RFC 7322 abstracts (placed between the title and the table of contents) and README files follow this convention; inserting a mandatory `## What it is` heading degrades readability compared to plain opening text.

### Outline approval precedes drafting

Running `suikou plot` creates a plan template under `.suikou/plans/` containing each section heading, the question that section answers, and a blank line for its one-line claim. If a section's core claim cannot be stated in one line, the reasoning is unfinished, and the plan surfaces that gap before prose is drafted.

Plan files stay outside version control because they record intermediate planning rather than final deliverables. CI therefore cannot inspect them, and plan verification runs only locally and inside an agent loop. That limitation is intentional: structural defects should be resolved before drafting begins rather than blocked at a pre-release check.

### Guidance alongside violation detection

Previous rules worked solely by flagging violations for removal. Listing violations indicates what to omit, not what content to supply.

To offer constructive direction, each template includes the question a section answers and the material expected inside it, presented before drafting through `suikou plot` and `suikou brief --doctype`. All guidance text lives in a single location, `structure::writing_rules`, so drafting instructions stay synchronized with lint diagnostics.

Default token output does not increase because the template is emitted only when `--doctype` is passed.

## D-31 Empirical testing removed two required sections from the how-to doctype

Each doctype's required sections originated from a published framework rather than invention. Based on Diátaxis, the how-to doctype initially required three sections: prerequisites, steps, and verification. Two of those three requirements failed immediately when tested against professional documentation.

Evaluating `howto` on 120 Kubernetes task pages flagged `Steps` as absent on all 120 pages and `Verify` as absent on 113 pages. Not a single page passed cleanly.

Heading frequency counts explain why. Among H2 headings across those pages, 111 use `{{%/* heading "prerequisites" */%}}` and 84 use `{{%/* heading "whatsnext" */%}}`. The remaining headings are task-specific titles such as `Create a namespace` or `Edit a Secret`, each naming the concrete operation performed.

In a how-to guide, the procedural steps constitute the document body rather than a single labeled section. Diátaxis describes a how-to guide as a sequence of steps, not as a document containing a literal `Steps` heading. Mandating that generic title would erase task-specific actions from the outline, contradicting the principle that headings alone should convey the progression of the document.

As a result, `steps` and `verify` were removed from the required list, while `prerequisites` remains mandatory.

### Re-evaluation exposed two additional defects

During the initial run, all 120 pages passed the `prerequisites` requirement—not because every page contained prerequisites, but because the rule was too permissive to catch omissions.

Lead-paragraph substitution had been determined solely by position, so any document opening with a paragraph automatically satisfied its first mandatory section regardless of meaning. Running `howto` against 120 concept pages reported zero findings, showing that the doctype failed to differentiate document categories.

Eligibility for lead-paragraph substitution is a property of the section rather than its ordinal position. Only sections whose purpose is introducing the subject carry `lead_ok`; prerequisites and context require explicit headings. After this change, 117 of the 120 concept pages report a missing required section, demonstrating valid discrimination.

Synonym matching previously checked only the document's declared language. Because Japanese Kubernetes translations retain the `{{%/* heading "prerequisites" */%}}` shortcode verbatim, matching solely against Japanese synonyms flagged 110 of 111 pages as missing the section. Matching was updated to check synonyms from both languages, since a heading's language may differ from the surrounding prose.

### Violation rates after fixes

| Corpus | Pages | Missing required section |
|---|---|---|
| English task pages | 120 | 9 (7.5%) |
| Japanese task pages | 111 | 6 (5.4%) |
| English concept pages checked as `howto` | 120 | 117 (97.5%) |
| Japanese concept pages checked as `howto` | 120 | 116 (96.7%) |

Both languages fall within the same range. The check flags nearly every mismatched document while reporting almost no violations on matching task pages, confirming that the doctype separates the two categories. Manual review of the flagged task pages shows that they genuinely omit `Before you begin`, and several declare `task` despite being explanatory articles (such as `Dependency on Docker explained`). Those cases represent deviations from Kubernetes's own template rather than linter false positives.

### Removed from validation, retained in guidance

The guiding question and scope notes remain inside the doctype definition. Both `suikou plot` and `suikou brief --doctype howto` continue asking how to perform the procedure and how readers confirm that it succeeded.

Automatable checks and pre-writing prompts are distinct sets. Explaining how to verify an outcome characterizes an effective procedure, yet detecting a heading named `Verify` does not reliably measure whether verification exists. Separating guidance from automated detection is the core principle of this decision.

### External validation limited to the how-to doctype

The required sections for `design`, `decision`, and `overview` have been tested solely against documents in this repository. Because those files were authored specifically to satisfy the doctype definitions, they provide no independent verification.

External benchmarking requires corpora with explicit document-type labels. Kubernetes defines `content_type` with values `task`, `concept`, `reference`, and `tutorial`, and only `task` maps to an existing doctype in this project. Diátaxis explanation and tutorial correspond to the other two categories, and additional doctypes will not be introduced until suitable external corpora are available for testing.

## D-32 The design doctype failed against its source Rust RFC corpus

The required sections of `design` were drawn from the Rust RFC template. Validating that claim required running the doctype against 200 RFCs from the top level of `text/` in `rust-lang/rfcs`, sampled downward from the highest RFC numbers where the template had stabilized. Evaluating a doctype against its source corpus provides the strictest possible test.

The initial run reported `Design` missing on all 200 RFCs, `Non-goals` on 199, and `Scope` on 198. Each of the three failures had a separate cause.

### Section name mismatch

The 200 missing-section reports for `Design` resulted from naming differences rather than an invalid requirement.

In the Rust RFC template, that material appears under `Guide-level explanation` and `Reference-level explanation`, occurring 157 and 148 times respectively across the corpus. Adding `Explanation` to the synonym list covers both headings, while `Implementation` and `Proposal` were added as widely used design-document section titles.

### Requiring sections absent from the template

Neither `Scope` nor `Non-goals` belongs to the Rust RFC template. Both originated in the Kubernetes Enhancement Proposal, meaning two templates had been combined into one requirement set.

Both sections were changed to optional while retaining their guiding questions and scope descriptions. As in D-31, `plot` and `brief` still ask authors to state boundaries and exclusions.

### Two parser defects

Heading indentation previously had no upper bound. Under CommonMark, four or more leading spaces denote an indented code block rather than a heading. A `#` inside an indented code block was misparsed as a level-one heading, making level one the top heading level of the document and hiding its actual sections. Heading indentation is capped at three spaces.

Fenced code blocks were previously stripped with a regular expression. When an outer fence enclosed a shorter inner fence, the expression closed prematurely at the inner fence and treated subsequent code as prose, causing lines like `# [dependencies]` to register as headings. A line-by-line scanner replaced the regular expression: a fence closes only on a line using the same marker character, at least as long as the opening fence, with no trailing content, matching CommonMark.

Both fixes were ported to the textlint preset, and both implementations report identical M-rule counts on real RFCs.

### Failure rate after fixes

After these corrections, 21 of the 200 RFCs (10.5 percent) report a missing section. Eighteen of those are not feature proposals—they are roadmaps, project group charters, team changes, and policy RFCs stored in `text/` that do not follow the feature template. The remaining three use bespoke headings such as `Proposed additions` or `Solution`.

Synonym additions stop at this point. Continuing to add custom headings would drive the failure rate toward zero by overfitting the sample rather than reflecting a standard; a heading qualifies for the synonym list only by appearing in a published template.

## D-33 The decision doctype passed validation and enabled order measurement

The mandatory sections for `decision` derive from Michael Nygard's Architecture Decision Record. Validation ran against 190 ADRs collected from 28 repositories via `research/structure/fetch_adrs.py`, which discovers records from the initial entry generated by `adr-tools` and excludes index files and templates that are not decision records.

| Rule | Out of 190 |
|---|---|
| Missing required section | 20 (10.5%) |
| Out-of-order sections | 0 |
| Long paragraph | 6 (3.2%) |
| Empty leaf section | 2 (1.1%) |

Unlike `howto` and `design`, this doctype held without modification. The difference lies in adopting a single template intact rather than combining multiple sources: `design` had blended the Rust RFC with the Kubernetes Enhancement Proposal, and `howto` had treated prose descriptions in Diátaxis as literal section headings, whereas `decision` follows the ADR structure directly.

### First measurement of section ordering

Checking section order requires at least two recognized doctype sections in the same document. Only 7 of 120 Kubernetes task pages contained two recognized sections, yielding no usable signal. In the ADR sample, 189 of 190 documents contain at least two recognized sections, and zero trigger an ordering warning.

Real-world records consistently follow the order of context, decision, and consequences, providing empirical support for keeping section order as a recommended check.

### Breakdown of the remaining 20 failures

Eleven follow MADR, which names its top-level headings `Context and Problem Statement` and `Decision Outcome` and nests consequences beneath `Decision Outcome`. Because matching checks only top-level headings, nested consequence sections are not detected.

Top-level-only matching remains unchanged. Inspecting deeper heading levels allows a subheading inside one section to falsely match another section and break the ordering check, as observed in D-31. Supporting MADR requires defining a separate doctype rather than searching nested levels.

Among the remaining nine records, several contain only `Status` and `Context`—omitting both the decision and its consequences, which constitutes a real structural gap—while others write `Proposal` instead of `Decision`.

Following the same boundary established in D-32, no additional synonyms are added.

## D-34 Evaluated natural-japanese rules yielded zero adoptions

`coji/natural-japanese` (MIT) is a writing skill for readable workplace Japanese comprising 28 detectors, a list of banned phrases, and a collection of translationese patterns. Evaluating whether any rule could transfer followed this repository's standard empirical process.

Under D-26, a rule qualifies for inclusion only when human and AI measurement distributions do not overlap, or when it cites a specific clause in a published style guide. Candidates may be compiled manually, while empirical measurement decides adoption.

### Measurement methodology

`corpus/cache/k8s/` pairs human and AI Japanese translations of identical source documents so topic differences cannot confound the comparison. The 798-document reference corpus was analyzed alongside them using scripts in `research/translationese/`.

### Results

| Candidate | Human | AI | Reference | Outcome |
|---|---|---|---|---|
| 「することができる」 | 2.43 | 0.85 | — | Reversed direction |
| Ten translationese patterns | near zero | near zero | — | Absent in technical prose |
| Conjunction starting a paragraph | 1.6% | 1.2% | 1.6% | No separation |
| Three consecutive identical sentence endings | 11.8% | 10.5% | 6.0% | No separation |
| Double negative | 0.16 | 0.11 | 0.16 | No separation |
| Three consecutive 「の」 | 3.67 | 3.03 | 2.84 | Higher in human text |
| 48-phrase catalogue | 1 at most | 5 at most | — | Below the G² threshold |

Except for the two percentage metrics representing paragraph share, all figures denote occurrences per 10,000 characters.

None of the candidates passed. Each rejected rule and its rationale are documented under `[rejected]` in `corpus/baselines.toml`.

### Why no metric separated human and AI prose

The banned-phrase catalogue was designed for essays and business prose. Expressions such as 「いかがでしたか」 and 「見ていきましょう」 never occur in technical documentation; out of 48 listed phrases, only 19 appear anywhere in the evaluated corpus. Consistent with D-28, language models produce different stylistic patterns depending on document genre.

Evaluating translationese requires attention to the baseline corpus. Because the human reference set consists of professionally translated English documentation, translationese structures are inherent to it, making it impossible to test whether prose reads as translated in absolute terms. What can be tested is whether AI translations appear more heavily translated than human translations, and the measurements show they do not.

### Adopted literature evidence

While no detector was adopted, the accompanying evidence matrix was incorporated as a reference. `corpus/reports/research/prose-rhythm-evidence-matrix.md` pairs published research with empirical measurements for sentence-length variance, burstiness, autocorrelation, TTR, and perplexity, classifying each as counter-evidential.

That independent study reaches the same conclusion as this repository. For the coefficient of variation of sentence length, it observes a 32.4 percent false-positive rate on human prose at the active threshold. For autocorrelation, it measures an effect opposite to the hypothesis and marks the detector for removal.

Independent confirmation from another author on a separate corpus strengthens these conclusions, so the citation is kept on record alongside the `[rejected]` list.

### Side-by-side comparison on a single document

Comparing rule lists alone does not indicate what each tool flags in practice, so both linters were executed on a model-generated Japanese design document.

| | suikou | natural-japanese |
|---|---|---|
| Findings | 13 across 5 rules, plus 4 document-level directions | 6 across 5 categories |
| Overlapping rules | none | none |

Their outputs were completely disjoint. suikou reported an item count written in prose, numbered headings, non-parallel list items, time-dependent expressions, and a Sino-Japanese word where a loanword predominates—each representing an issue that breaks on subsequent edits or becomes outdated. natural-japanese flagged clichés, an inanimate grammatical subject, translationese, and prose rhythm—issues where wording sounds unnatural.

Both tools flagged the same opening sentence for different reasons: one for a time-dependent word and the other for a cliché.

On a professionally written Japanese translation of a Kubernetes task page, suikou reported two findings and natural-japanese reported one, demonstrating low noise from both tools.

### Finding volume across a matched corpus

Across twelve human translations and twelve AI translations of identical source documents, total findings were distributed as follows.

| | Human | AI | Ratio |
|---|---|---|---|
| suikou | 43 | 62 | 1.44 |
| natural-japanese | 87 | 82 | 0.94 |

Per-rule counts explain the volume distribution. `translationese` reported 13 findings on human text versus 2 on AI text, and `translationese_morph` reported 19 versus 2. Both skew toward human translations, aligning with the earlier result: because the human baseline consists of professional English-to-Japanese translations, translationese features occur frequently within it.

### The single candidate showing the expected direction

Only `repeated_sentence_lead`—which triggers when the first two morphemes of a sentence repeat six times in one document—fired more heavily on AI text. Because suikou lacked an equivalent detector, it was benchmarked using the same methodology.

| Corpus | Documents | Documents triggering | Per 100 sentences |
|---|---|---|---|
| Human translation | 39 | 35% | 14.2 |
| AI translation | 78 | 50% | 16.4 |
| Reference corpus | 60 | 26% | 10.6 |

Although the direction matches the hypothesis, the distributions overlap. The AI-to-human ratio is 1.15, and 26 percent of the reference corpus triggers the rule. Because adoption requires non-overlapping ranges, this candidate fails the criterion.

Its output format also conflicts with repository constraints. Because the detector flags every matching sentence, a single 71-sentence document generated 17 findings, violating the requirement that each rule report a bounded number of locations.

The rule was not adopted, though its measurements remain recorded as the lone candidate showing the expected direction.

## D-35 Time-dependence is determined by explicit anchors rather than tense

Language models over-adapt to their immediate session context. When drafting during a session, a model treats that session's timestamp as the document's permanent present, producing statements like `現在レイテンシが悪化しており` that hold true only on the day written.

Re-grounding M6 on this context-anchoring mechanism rather than on general document staleness explains why this rule alone fails under a brief instruction and requires spelling out every prohibited term explicitly, as established empirically for `brief`.

### Verb tense does not predict staleness

A proposal to prohibit temporal expressions altogether so documents remain timeless was rejected.

| Sentence | Tense | Becomes outdated |
|---|---|---|
| `2026年3月に2.5倍になった` | Past | Never |
| `現在は640ミリ秒である` | Non-past | By tomorrow |

Whether a statement becomes outdated depends on whether an absolute anchor is present.

Targeting verb tense would invalidate established doctypes. As verified across 190 published ADRs in D-33, a decision record's context section relies on past tense. Procedural ordering also uses tense forms without depending on when the text is read.

### Formalizing the exception with checkable anchors

Because subjective exceptions cannot be verified mechanically, exemptions are defined strictly through detectable anchors.

When the same sentence includes a calendar year, a version number, or a numbered document identifier, the rule does not trigger. For instance, `lindera 6.0.0 で現在の素性の順序を確認した` states a past fact that will not become outdated.

Anchor detection operates strictly within each sentence; a year in an adjacent sentence does not exempt the target sentence. Only a `v`-prefixed string or a three-part version number qualifies as a version anchor, preventing ordinary decimal values from triggering the exemption. Treating `2.5 times` as an anchor would suppress every finding in its sentence, a bug observed while implementing this rule.

### Expressions beyond static word lists

Relative durations measured from the present contain numeric quantities, so no fixed word list can enumerate them. Expressions such as `直近3ヶ月`, `過去2年`, and `先週` are matched via patterns instead.

Testing on a real document confirmed this gap. On a model-written design document, M6 caught `現在`, `現時点`, `今後`, and `既存の`, yet missed `直近3ヶ月でリクエスト数が約2.5倍に増加した`.

The added terms complete the set listed in Google's timeless-documentation guidance alongside `recently`, `soon`, and `new`, extending an already cited guideline rather than introducing an untested hypothesis.

### Measurement results

| Corpus | Before | After |
|---|---|---|
| 60 Japanese task pages | 119 findings / 36 documents | 123 / 36 |
| 60 reference documents | 179 / 39 | 185 / 39 |
| 39 AI translations | 85 / 26 | 92 / 27 |

The increase is minor because reference documentation rarely relies on unanchored time references. Across 200 documents, the anchor exemption suppressed one finding: `既存のHyper-V分離サポートは、v1.10の試験的な機能であり`, which documents behavior tied to `v1.10` and therefore remains accurate.

Every document in this repository passes both before and after this change.

### Out-of-scope temporal expressions

Past tense itself, descriptions of ongoing conditions, and expressions of sequence are not targeted. Procedures require explicit ordering and decision records require historical context; removing them strips useful information from readers without providing any benefit.
## D-36 Reducing report output by a tenth while increasing detail

This tool operates under an output budget that prohibits increasing emitted token volume. Each rule's character cost was measured against the diagnostic value it provides.

### Rule detection rates and output cost

Per-document averages were measured across 39 AI translations and 39 human translations of identical source pages.

| Rule | AI | Human | Ratio | Chars per finding |
|---|---|---|---|---|
| `maint/time-dependent` | 2.36 | 2.26 | 1.05 | 59 |
| `register/prefer-katakana` | 1.36 | 0.64 | 2.12 | 84 |
| `register/rare-wago` | 1.33 | 0.41 | 3.25 | 60 |
| `maint/parallel-items` | 0.44 | 0.41 | 1.06 | 69 |
| `structure/long-paragraph` | 0.23 | 0.18 | 1.29 | 88 |
| `maint/item-count` | 0.18 | 0.10 | 1.75 | 93 |
| `maint/list-lead-in` | 0.00 | 0.46 | 0.00 | 92 |

Register rules distinguish AI translations from human ones most effectively. The M rules derive from an established style guide and trigger on human-authored text as well, which aligns with the design choice in D-09 rather than contradicting it.

In terms of total findings, `maint/time-dependent` accounts for the largest share. Its 1.05 ratio offers no signal about authorship, yet the rule remains enabled because it reflects a published guideline and resolving its findings improves the document.

### Excerpts that omitted the matched text

Previously, the snippet printed next to each location consisted of the line's leading 60 characters. Whenever a match occurred past that prefix, the snippet left it out entirely. Lines containing multiple findings repeated that same 60-character prefix for every entry, producing three identical snippets for three separate findings with no indication of which term required editing.

Reports instead lead with the matched string inside a compact context window. Window length varies by language because fourteen Japanese characters span roughly a clause whereas fourteen English characters cover only two words. English excerpts use a width of twenty characters, keeping total report length comparable to the earlier fixed sixty-character prefix.

### Excluding numbered document titles

M3 flags manually numbered headings because inserting or deleting sections forces renumbering. A document title behaves differently: an ADR titled `# 3. Title` uses that number as a permanent identifier. Across 190 published ADRs, 155 triggered the rule on their title. Exempting the leading level-one heading lowers that count to 11.

### Resolving contradictory heading advice

`register/prefer-katakana` favors loanword terminology, yet the section-heading synonym table listed only Sino-Japanese variants. As a result, a decision record using `## コンテキスト` received a missing-context warning—one rule flagging a heading produced to satisfy another. The synonym table includes loanword forms as well to eliminate this conflict.

### Output size comparison

| Corpus | Before | After |
|---|---|---|
| 60 reference documents | 71,129 | 61,447 |
| 60 ADRs | 38,704 | 30,972 |
| 60 RFCs | 58,745 | 58,597 |
| 39 AI translations | 46,979 | 42,272 |

Combined character volume drops from 215,557 to 193,288, a reduction of a tenth. Both the narrower excerpt window and the exemption for numbered titles contribute to this decrease. Because every location entry includes the matched text directly, the shorter report provides more actionable detail.

## D-37 Separating word choice from orthography and exporting the glossary

Choosing vocabulary intuitively often produces awkward native Japanese coinages. As documented in D-27, `検証` was replaced with `確かめ` solely to reduce the kanji ratio. While `register/rare-wago` detects such wording after drafting, writers lacked an explicit criterion for choosing words up front.

Reviewing the formal-writing guidance in [yomiyasu](https://github.com/nanaism/yomiyasu) (MIT License, Copyright (c) 2026 nanaism) yielded a structured way to make that decision through targeted questions. No phrasing is borrowed from that source; only the evaluation framework was adapted, using original wording.

### Decision questions for word choice

Apply these questions in order.

1. Would a practitioner writing in this domain select this term in a specification or procedure?
2. Does the expression translate back into English word for word?

Answering no to the first question and yes to the second identifies a literal translation copied directly from English.

The first question underscores that recurrence alone proves nothing. Because phrasing from one AI-authored document propagates into subsequent ones, finding a term elsewhere in this repository does not demonstrate standard usage. Since a model authored the documents here, that caution applies directly to this repository.

### Basis for separating terms and orthography

Lexical choice and spelling rely on different authorities, so the glossary tracks them separately.

| Category | Determines | Authority |
|---|---|---|
| `term` | Word selection | Corpus frequency and PLaMo Translate output |
| `orthography` | Spelling form | JTCA guideline verified per word against the corpus |

Empirical testing demonstrated why a single mechanism cannot handle both. Translating the same English word across separate sentences, PLaMo Translate output both `コンピュータ` and `コンピューター`. It appended the long-vowel mark for `サーバー`, `ユーザー`, and `クラスター`, yet omitted it for `ブラウザ`, `パラメータ`, and `フォルダ`.

A translation model can identify the right word, but it cannot enforce consistent spelling. Spelling conventions require a published rule.

### Disagreement between the guideline and corpus usage

The third edition of the JTCA loanword orthography guideline prescribes a trailing long-vowel mark for English endings -er, -or, -ar, and -y.

Measured across 4.38 million characters, usage confirms the guideline for -er, -or, and -ar. However, -y trends in the opposite direction: `プロパティ` appears 870 times compared with 3 for `プロパティー`. Similarly, although `コンテナ` ends in -er, technical usage favors omitting the mark by 1783 to 95.

Each entry is therefore decided through corpus measurement rather than inferred mechanically from the guideline. Any word that diverges from the guideline receives the `measured-against-jtca` marker so the exception remains documented.

### Exporting the glossary in portable formats

`crates/suikou-core/data/glossary_ja.toml` is the canonical source file, from which `glossary/suikou-ja.prh.yml` and `glossary/suikou-ja.csv` are generated.

The prh format was selected because prh is widely adopted for checking Japanese orthographic variants and its rule files work directly in textlint without modification. Passing the generated dictionary to textlint detected the spelling variants and automatically normalized them with `textlint --fix`.

### Omitting single-character calques from this rule

`glossary/variant` checks orthographic variants and calques longer than one character.

Substring matching on a single kanji produces widespread false matches, such as capturing `題` inside `問題`. Running a substring count on the reference corpus turned up 613 matches for `題`, almost all belonging to ordinary compounds such as `問題`, `課題`, and `話題` rather than the calque. Identifying single-character cases requires morphological analysis, which `prefer-katakana` already handles.

### Existing inconsistency in this repository

Running the rule uncovered `サーバ` in four documents within this repository, which were updated to `サーバー` to match the glossary.

The check also triggers on 7 of 60 reference documents and 10 of 60 Kubernetes task pages. These hits are valid findings rather than false positives: the reference corpus itself mixes 591 occurrences of `サーバー` with 130 of `サーバ`, and flagging minority variants is the rule's purpose.

## D-38 Counting orthography per word and defaulting to the long vowel on ties

### Context

The spelling-variant policy underwent three revisions.

Initially, the long-vowel mark was omitted across all entries (`サーバ`, `コンピュータ`). A second policy added the mark everywhere based on the third edition (2015) of the JTCA katakana guideline, which specifies a trailing long-vowel mark for `-er`, `-or`, `-ar`, and `-y`.

Neither blanket policy reflected actual usage in the reference corpus.

### Decision

Choose each word's spelling from its majority form in the reference corpus. Apply the long-vowel form only when counts are inconclusive—when the majority fails to reach twice the minority count or total occurrences are fewer than 50.

### Rationale

Each policy was evaluated across 12 words totaling 8,540 occurrences.

| Policy | Usage disagreement | Incorrect words |
|---|---|---|
| Long vowel throughout | 45.9% | 5 |
| No long vowel throughout | 54.1% | 7 |
| Counted per word | 9.5% | 0 |

Either uniform rule conflicts with corpus usage roughly half the time. Because `サーバー` and `コンピュータ` are both majority forms in the reference corpus, any single blanket rule inevitably gets one wrong.

The long-vowel mark serves as the fallback because the JTCA guideline recommends it, leaving no basis to override a published standard when corpus counts are inconclusive.

### Consequences

Orthography and word choice remain separated because they rest on different authorities: word choice depends on how narrowly meaning is established, whereas orthography depends on usage data and published rules. `glossary_ja.toml` stores them under separate `[[orthography]]` and `[[term]]` sections.

Machine translation resolves word choice reliably but not spelling consistency. PLaMo Translate generated both `コンピュータ` and `コンピューター` for the same source word in different sentences. On word choice, it matched human translators across 90.6% of 200 aligned paragraphs, and all three disagreements involved an alternate form of the same word rather than an incorrect term.

Words absent from the corpus cannot be counted, so the fallback guarantees a definite spelling for out-of-corpus entries.

## D-39 Requiring only a lead paragraph for READMEs and adding an opening-form rule

### Context

Model-generated READMEs frequently include internal author notes—work status, testing observations, or statements declaring the document's purpose—that offer no value to readers.

According to Diátaxis, most documentation defects arise when a single page attempts to serve multiple purposes simultaneously. Personal working notes and a README fulfill distinct needs.

Whether the `overview` document type fit READMEs had remained unmeasured and was tracked as an open item in TASKS.md.

### Decision

Add a `readme` document type whose sole required element is the lead paragraph.

Remove `usage` from the required sections of `overview` and broaden its heading synonyms.

Add the `structure/lead-opener` rule to flag opening patterns that published documentation avoids.

### Rationale

A corpus of 240 READMEs was assembled from prominent open-source projects, selected by star count across 8 languages and capped at 3 repositories per organization (spanning 199 organizations) so neither a single ecosystem nor a single organization would bias the sample.

Evaluating those files with `overview` reported a missing required section in 205 cases (85%). This matches the findings in D-31, where `howto` dropped its required steps section, and D-32, where `design` dropped its required scope section.

| Section | Matched by heading |
|---|---|
| Install | 62% |
| Contributing | 53% |
| License | 49% |
| Documentation | 41% |
| Usage | 22% |

Even the most frequent section appears in only 62% of files, so mandating it would fail two READMEs in five. README structure does not reside in heading names.

Instead, README structure is defined by the lead paragraph.

| Metric | Result |
|---|---|
| Contains a lead paragraph | 78% (187/240) |
| Lead within 300 characters (among those with a lead) | 83% (156/187) |
| Median lead length | 121 characters |
| Median first-heading position | 13% into the document |

Requiring only a lead paragraph triggers on 11 of the 240 READMEs (5%). Three of those are written in Chinese, which lies outside this tool's supported scope. Another is RxJava, which places the next release date in a heading before defining what RxJava is.

Question-style headings were added to the synonym list after encountering `## What's Rails?`. Although this pattern can match `What's new`, that collision happens once across the 240 READMEs while matching legitimate question headings 21 times.

The opening-form rule includes only patterns with zero occurrences across 831 English lead paragraphs.

| Pattern | README | Rust RFC | ADR | Reference (en) |
|---|---|---|---|---|
| Starts with generalities | 0/199 | 0/20 | 0/10 | 0/602 |
| Starts with project origin or history | 0/199 | 0/20 | 0/10 | 0/602 |
| Declares the document's purpose | 0/199 | 0/20 | 0/10 | 0/602 |
| Refers to itself | 1/199 | 0/20 | 0/10 | **37/602** |

In Japanese, the first three patterns were likewise absent across 653 lead paragraphs from the reference corpus.

Self-referential openings (`This document describes`, `本文書は`) remain outside the rule. They appear in 6% of English reference documents, where API documentation uses them effectively. Although this is the most recognizably machine-written opening among the four patterns, corpus evidence confirms its acceptance in practice.

Tested against 2,080 published documents—240 READMEs, 200 Rust RFCs, 190 ADRs, 652 English reference documents, and 798 Japanese reference documents—the rule produces zero findings.

### Consequences

README working notes are addressed through opening structure rather than banned vocabulary. Established open-source projects also use terms such as `currently` and `TODO`—45 of the 240 READMEs include `currently`—leaving no basis for prohibiting them.

However, that initial count combined two distinct usages. In prominent open-source repositories, `currently` and `Roadmap` inform readers about upcoming plans, support adoption decisions, and invite contributions rather than serving as internal author notes. Vocabulary alone could not distinguish them because the difference lies in what a sentence gives the reader rather than the words chosen, a distinction addressed in D-40.

Lead paragraphs, in contrast, follow a clear convention: make the subject the grammatical subject and state what it is, without opening on background, intent, or history.

This rule does not detect working notes directly, so notes placed later in a document remain outside its scope. Requiring a subject-first lead moves such notes out of the opening; removing them from body sections falls to the convention that every section must answer the question implied by its heading.

## D-40 Judging sentences by reader value rather than vocabulary

### Context

D-39 determined that vocabulary alone could not catch internal author notes, because 45 of 240 prominent READMEs contain `currently` and 48 include a Status or Roadmap heading.

That measurement conflated two distinct usages.

In prominent open-source repositories, `currently` and `Roadmap` address readers directly: they communicate plans, aid adoption decisions, invite contributions, and give readers a concrete next step.

Agent-authored notes serve the opposite function by recording context for the agent's own subsequent sessions without offering anything useful to readers.

Because identical words serve different purposes, filtering on vocabulary alone cannot separate them.

### Decision

Evaluate sentences based on what they communicate to the reader.

Add the `structure/work-note` rule to flag statements focused on the work process itself: what was attempted, what was discovered, work progress status, or a prior state.

Control the rule by document type, because explaining past attempts and why they failed is central to design documents and decision records. `work_notes_ok` in `structure.toml` governs this setting.

### Rationale

Across 240 prominent READMEs, 307 sentences with forward-looking wording were classified by location.

| Location | Count | Share |
|---|---|---|
| Under a dedicated heading | 125 | 41% |
| Within explanatory prose | 182 | 59% |

Among the 182 sentences placed within explanatory prose, **none** described internal work progress. Of those, 17 gave the reader an actionable step and the remainder described features or plans.

The subject of the sentence—not its vocabulary—separates these categories.

| Pattern | README | Reference (en) | Reference (ja) | Rust RFC | ADR |
|---|---|---|---|---|---|
| What was attempted | 0.4% | 0.2% | 0.1% | 4.5% | 3.2% |
| What was discovered | 0% | 0.3% | 0.1% | 7.5% | 1.6% |
| Work progress status | 0% | 0% | 0.1% | 0% | 0.5% |
| A prior state | 0% | 0.3% | 0.3% | 5.0% | 0.5% |

Across reader-facing documentation, these patterns appear in 0.1% to 0.4% of files. In Rust RFCs and ADRs they range from 1.6% to 7.5%, because documenting the investigation itself is the purpose of those formats. That difference justifies toggling the rule by doctype.

Candidate patterns for `we refactored` and its Japanese counterpart were excluded.

In English, 8 of 11 occurrences pointed readers toward a destination or updated name—for example, `moved to their own
repositories`, `renamed Redis Open Source with the v8.0 release`—telling them where to look or what term to use. The remaining three consisted of an FAQ heading and a naming anecdote.

In Japanese, the pattern cannot be separated from an ordinary verb phrase: `フォーカスを移動した` (meaning the focus moved) matches it, and all 43 matches in the reference corpus were of this type.

| Corpus | Applied doctype | Findings |
|---|---|---|
| 240 READMEs | `readme` | 0 |
| 200 Rust RFCs | `design` | 0 |
| 190 ADRs | `decision` | 0 |
| 652 reference (en) | `reference` | 3 (0.5%) |
| 798 reference (ja) | `reference` | 5 (0.6%) |

### Consequences

An identical sentence is treated as relevant content in one document type and extraneous commentary in another: `We tried another approach and it did not work` triggers a finding in a README yet passes in a decision record.

This behavior differs fundamentally from vocabulary checks. Whereas `register/rare-wago` relies purely on frequency without examining context, `structure/work-note` alters its verdict on identical wording according to the document type.

Documents with no declared type are skipped because whether they target external readers cannot be determined. Listing a file under `[paths]` in `.suikou/structure.toml` enables the rule for it.

Plans and calls for contributions placed under dedicated headings are not flagged. Because 41% of prominent open-source READMEs organize them that way, readers can skip them easily. Rather than banning plans from READMEs, the rule expects a heading to announce them.
## D-41 Per-doctype threshold calibration and rule adjustments

### Context

Applying a single set of metric thresholds across both entry-point pages and reference documentation produced widespread false positives. Under the default configuration, `en.mattr100` flags 70% of 240 well-known open-source READMEs versus 15% of 652 reference documents, while `en.simile_marker_per_1k` flags 74% of those READMEs.

A 70% flag rate across an entire document genre indicates a miscalibrated threshold rather than pervasive writing defects. User feedback confirmed this distinction: an entry-point README is less formal than technical pages stored under `docs/`.

### Decision

Profiles support per-doctype adjustments capable of changing a threshold, disabling a metric, or suppressing a local rule.

Every adjustment must declare a `reason`, and a test enforces this requirement across all built-in entries. Each adjustment records an explicit agreement with the user instead of an automatic judgment by the tool.

Configuration layers merge in a fixed sequence: built-in profile, built-in doctype adjustment, project-level override, and project-level doctype adjustment.

### Rationale

Empirical measurements covered 240 English READMEs (199 organizations across 8 languages) and 150 Japanese READMEs (144 organizations).

| Metric | README | Reference | Ratio |
|---|---|---|---|
| `en.mattr100` | 70% | 15% | 4.7 |
| `en.prose_ratio` | 32% | 11% | 2.9 |
| `en.simile_marker_per_1k` | 74% | 45% | 1.6 |

Continuous prose proportion varies threefold depending on the document genre.

| Corpus | Measured `prose_ratio` |
|---|---|
| 240 READMEs | 0.170 |
| 652 reference (en) | 0.427 |
| 200 Rust RFCs | 0.544 |

Lists and code blocks dominate READMEs, leaving 17% prose compared with 43% in reference pages and 54% in Rust RFCs. The default `en.prose_ratio` threshold of 0.65 places every README below the acceptable bound.

Applying per-doctype adjustments lowers README flag rates while leaving the reference corpus unchanged.

| Metric | README (before) | README (after) | Reference |
|---|---|---|---|
| `en.mattr100` | 70% | 6% | 15% |
| `en.prose_ratio` | 32% | 7% | 11% |
| `en.simile_marker_per_1k` | 74% | 0% | 45% |

Across the 150 Japanese READMEs, adjusted flag rates fall between 0% and 2%.

Differences in register do not shift all metrics in the same direction.

| Metric | README (ja) | Reference (ja) |
|---|---|---|
| `ja.kango_ratio` | 0.620 | 0.521 |
| `ja.mattr100` | 0.752 | 0.674 |
| `ja.renyo_te_ratio` | 10.16 | 6.00 |

Japanese READMEs contain more Sino-Japanese compounds than reference documents because feature and component names concentrate compound vocabulary. Uniformly relaxing all limits for entry-point pages would therefore misalign with the data; each metric requires its own direction of adjustment.

### Consequences

Evaluation thresholds for a given metric vary by doctype. To preserve traceability of which rules govern each document, doctype adjustments cannot add new metrics; adding metrics belongs exclusively to global profile overrides.

No local rule is suppressed by default for any built-in doctype. The most frequent local findings on READMEs—`maint/list-lead-in` with 340 hits and `maint/parallel-items` with 271 hits—reflect established style guidance that remains valid in READMEs. Projects can still use the suppression mechanism in their own configuration, even though built-in profiles leave it unused.

Files with no declared doctype receive no adjustments. Enabling doctype adjustments requires either mapping the file under `[paths]` in `.suikou/structure.toml` or specifying `doctype:` in its front matter.

## D-42 Dedicated log doctype and warning-aware verification

### Context

Adding `structure/work-note` produced 11 findings across this repository: 7 in `TASKS.md`, 3 in `decisions.md`, and 1 in `metrics.md`.

Ten of those findings were false positives. Because CLAUDE.md designates `TASKS.md` and `decisions.md` as the proper destinations for work records, the rule was paradoxically instructing a decision log to relocate its own entries to the decision log.

Both files carried the `reference` doctype solely because it imposes no mandatory sections. As a result, the type system conflated document purpose with section requirements.

A separate verification bug appeared alongside this issue. Because `suikou check --quiet` exits 1 only for errors and exits 0 when warnings occur, checks gated solely on the exit code missed 47 warnings despite CLAUDE.md requiring zero errors and zero warnings.

### Decision

A dedicated `log` doctype is added for record-keeping documents such as decision logs, task lists, and change histories. It enables `work_notes_ok` and mandates no required sections.

Both `TASKS.md` and `decisions.md` are reassigned to this doctype.

Verification counts reported findings directly instead of checking the command exit code.

### Rationale

The `log` doctype adds no new checks; it only relaxes `reference`. Even without measurement on an external corpus, relaxing a restriction does not introduce the false-positive risk of adding a new rule.

Reassigning the log files cleared their warnings, whereas the single remaining finding in `metrics.md` proved valid on inspection: a reference document defining terms included a historical remark stating that substitution had previously been decided by position. Rewriting that passage as a definition and linking D-31 for the historical account reduced work-note findings to zero across the three documents.

The other 47 warnings originated in this repository's prose after sections drafted during that session caused the files to exceed the warning thresholds. Every vocabulary replacement was selected by comparing frequencies in the reference corpus.

| Original word | Reference corpus | Replacement | Reference corpus |
|---|---|---|---|
| `読み手` | 0 | `読者` | 13 |
| `向き` | 54 | `方向` | 155 |
| `測る` | 0 | `測定` | 63 |
| `要る` | 0 | `必要` | 3,503 |
| `入り口` | 1 | `起点` | 20 |

Intuition alone gave no indication that `読み手` was unusual; only corpus frequency counts showed that it has zero occurrences in the reference corpus.

### Consequences

Total findings across the repository's documentation dropped from 58 to 0.

Because the exit code reflects errors alone, the verification command checks output lines instead.

```sh
for f in <all Markdown>; do suikou check "$f" --format text; done | grep -c ':[0-9]*:[0-9]*:'
```

Doctype definitions must separate document purpose from required section structure. Both `reference` and `log` require no specific sections yet fulfill different roles. The `work_notes_ok` flag is the first field to encode that distinction, and additional fields can handle comparable requirements for other rules.

## D-43 Word-count gating for density metrics and dropping uncalibratable metrics per doctype

### Context

Following the README recalibration in D-41, evaluating the remaining doctypes uncovered a similar problem on ADRs. Running the `decision` doctype across 190 ADRs triggered `en.mattr100` on 45%, `en.prose_ratio` on 45%, and `en.simile_marker_per_1k` on 75%.

Further analysis showed that the simile metric's high flag rate was not driven by doctype. Instead, its trigger rate declines monotonically as word count increases.

| Word count | Flag rate |
|---|---|
| 0 to 400 | 86% |
| 400 to 800 | 47% |
| 800 to 1,250 | 24% |
| 1,250 to 2,000 | 16% |
| 3,000 to 5,000 | 5% |

These measurements span 1,042 documents drawn from the reference corpus, Rust RFCs, and ADRs.

### Decision

A word-count gate is applied to `en.simile_marker_per_1k`: documents shorter than 1,250 words are exempt from threshold comparison.

For `decision`, `en.prose_ratio` is disabled, while `en.mattr100` is recalibrated for both `design` and `decision`.

### Rationale

Both analytical limits and corpus measurements support this cutoff. Given a threshold of 0.8 per 1,000 words, a single marker meets that threshold at 1000 ÷ 0.8 = 1,250 words. Below that length, any document has either zero markers or enough with one to pass, leaving no usable granularity; empirical flag rates increase sharply below the same cutoff.

The gate runs during threshold comparison rather than metric computation. Because density is well defined regardless of length, preserving the raw calculation keeps golden tests compatible with the reference implementation.

Placement differs from `MIN_TE_FOR_RATIO` in `ja.renyo_te_ratio` because the underlying issues differ: that gate prevents computing an undefined ratio over a tiny denominator, whereas this gate suppresses comparisons on a well-defined number that lacks resolution.

Once gated, flag rates fell across every doctype, removing any need to disable the metric per doctype.

| Doctype | Before | After |
|---|---|---|
| `readme` | 74% | 14% |
| `design` | 16% | 6% |
| `decision` | 75% | 4% |
| `reference` | 45% | 1% |

The 1% reference-corpus rate aligns with the metric's documented human range of 0.84 to 2.54. Because the default threshold of 0.8 separates human prose from machine output rather than using a Tukey fence, `suikou baseline` reporting that it cannot calibrate this metric on any corpus signals a methodological difference rather than a broken metric.

The remaining 14% rate on READMEs reflects true positives. The 34 flagged READMEs have a median of 2,370 prose words compared with 1,241 for the 57 unflagged ones, ruling out insufficient prose: long, prose-heavy READMEs simply omit markers on their comparisons. The per-doctype exclusion for `readme` was therefore removed.

For `decision`, `en.prose_ratio` is dropped because `suikou baseline corpus/cache/adrs` computes a calibrated bound of -0.18, outside the metric's valid range. Because the distribution is too wide to bound reliably, disabling the metric avoids inventing an arbitrary cutoff. Its default human range of 0.66 to 0.97 reflects prose-heavy documentation and does not fit terse, template-structured records.

By contrast, `en.mattr100` calibrated to 0.76 for `design` and 0.88 for `decision`. Both proposals and decision records shift terminology with each topic and exhibit low lexical repetition.

| Doctype | `mattr100` | `prose_ratio` | `simile` |
|---|---|---|---|
| `readme` | 6% | 7% | 14% |
| `design` | 0% | 4% | 6% |
| `decision` | 0% | 0% | 4% |
| `reference` | 15% | 11% | 1% |

### Consequences

High flag rates trace back to distinct root causes, each paired with its own fix.

| Cause | Remedy |
|---|---|
| Insufficient resolution at short document lengths | Gate the metric across all doctypes |
| Distribution shifts across doctypes | Adjust the threshold per doctype |
| Distribution too dispersed to bound | Disable the metric for that doctype |

Initially blaming doctype for simile flags overlooked the real driver, which was document length. Applying a per-doctype exclusion prematurely leaves the underlying defect intact elsewhere: excluding simile markers for `readme` in D-41 left the 75% flag rate on `decision` hidden. Isolating the root cause must precede selecting a remedy.

Because no Japanese corpus of ADRs or design proposals exists, Japanese thresholds remain unadjusted: `ja.mattr100` and `ja.prose_ratio` keep their defaults for these doctypes.

## D-44 Undated GitHub documents do not form a human reference corpus

### Context

Japanese thresholds for `design` and `decision` remained at their defaults because no Japanese corpus of ADRs or design documents existed.

GitHub code search supplied a candidate corpus of 123 files from 95 organizations, filtered to contain at least 300 hiragana and katakana characters. Default thresholds produced very high flag rates on these files.

| Metric | 67 Japanese ADRs | 56 Japanese design docs |
|---|---|---|
| `ja.mattr100` | 86% | 82% |
| `ja.prose_ratio` | 88% | 87% |
| `ja.list_ratio` | 82% | 82% |
| `ja.renyo_per_1k` | 43% | 39% |

Although calibration would lower those rates, verifying whether the files were actually human-written came first.

### Decision

No thresholds are calibrated from this corpus, leaving the Japanese settings for `design` and `decision` at their defaults.

The collected files are retained because filtering by each file's own commit timestamp may make the subset usable.

Every subsequent effort to assemble a human reference corpus must first define a method for verifying that its documents predate widespread LLM use.

### Rationale

The tool's own diagnostics quantified the contamination. The `register/rare-wago` rule, designed as an indicator of machine-generated prose, flags native-Japanese terms repeated where professional technical writing avoids them.

| Corpus group | `register/rare-wago` | `maint/parallel-items` |
|---|---|---|
| Reference corpus, concept pages, human translation (67) | 4% | 35% |
| Kubernetes task pages, human translation (40) | 20% | 52% |
| Procedures collected from GitHub (160) | 35% | 61% |
| ADRs collected from GitHub (67) | 31% | 71% |

GitHub-sourced groups trigger these machine-writing markers far more often than human translations, reaching 31% to 35% on `register/rare-wago`—eight times the 4% rate of the reference corpus.

Genre differences and contamination both contribute to these figures. Genre accounts for part of the spread, as concept pages register 4% while task pages reach 20%. Comparing task pages directly against GitHub procedures still leaves a gap of 20% versus 35%, showing that genre alone does not explain the difference.

Among 25 sampled ADRs, 8 came from repositories created before 2023. Because a repository's creation date does not indicate when a specific ADR was written, filtering by repository creation date is insufficient.

Calibrating against a contaminated corpus shifts thresholds toward machine-generated style, reversing the purpose of the thresholds.

### Consequences

Validating corpus provenance falls on whoever supplies input to `suikou baseline`. Because `baseline` assumes every input document is human-authored, it performs no authorship verification itself.

Existing diagnostics provide a practical screen: comparing `register/rare-wago` and `maint/parallel-items` flag rates against the reference corpus exposes severe contamination. Any sample running eight times above the reference rate is unfit as a human baseline.

Provenance records for the stored corpora appear below.

| Corpus | Source | Human authorship |
|---|---|---|
| `pro_ja`, 798 | Japanese translations of k8s, MDN, Vue, React, and the Rust book | Human translation |
| `pro_en`, 652 | English originals of the same documentation | Human |
| `rfcs`, 200 | Rust RFCs | Human; proposals span years before LLMs |
| `adrs`, 190 | Published English ADRs | Unverified |
| `readmes`, 240 | READMEs selected by star count | Unverified |
| `adrs_ja`, 123 | GitHub code search | **Contaminated** |
| `howto_ja`, 200 | GitHub code search | **Partly contaminated** |

The same check was applied to the English `adrs` and `readmes` corpora. Because `register/rare-wago` is limited to Japanese, maint rules acted as the proxy indicator.

| Corpus group | `maint/parallel-items` | `maint/trailing-etc` |
|---|---|---|
| `pro_en`, 652 (reference) | 51% | 4% |
| `rfcs`, 200 | 58% | 17% |
| `adrs`, 190 | 28% | 5% |
| `readmes`, 240 | 43% | 24% |

No English group approaches the eightfold gap seen in Japanese, and `adrs` scores below the reference corpus at 28% compared with 51%. The calibrations adopted in D-41 and D-43 therefore rely on corpora that pass this screen.

On `maint/trailing-etc`, `readmes` reaches 24% versus 4% in the reference corpus, six times the reference rate. Ending feature lists with `etc.` is an established README convention that predates LLMs, and selecting repositories by star count includes many older files, attributing this elevation to genre.

Because D-28 rejected adding an English counterpart to `register/rare-wago`, English screening depends solely on maint rules, yielding weaker contamination detection than in Japanese.

## D-45 Restricting M2 to forward-referencing counts

### Context

M2 flags item counts written in running prose because adding or deleting an item invalidates the stated number.

The earlier implementation scanned prose without checking what each count referenced. TASKS.md documented the resulting false positives—flagging ordinary explanatory prose that states a count without a following list—and cited `tests/golden/input/ja_prose.md`:

```
無効化の方法は大きく分けて二つある。時間で切る方法と、変更を検知して切る方法である。
```

Here, the count and the listed items resolve in the same sentence. Adding a third method requires rewriting that sentence, so no separate text can go stale.

### Decision

M2 triggers only when a stated count points forward to content outside the sentence.

A sentence qualifies when it contains an explicit forward-pointing cue—以下, 次の, or 下記—that introduces upcoming items.

A sentence also qualifies when a list, heading, or table follows immediately, forming a separate structure that can be edited independently of the prose.

Finally, a sentence qualifies when subsequent prose introduces items using enumerating markers such as 第一に, 1つ目, or まず.

### Rationale

All 168 findings across 798 reference documents were classified by marker presence and following structure.

| | List | Heading | Prose | Nothing |
|---|---|---|---|---|
| With 以下/次の | 38 | 4 | 14 | 6 |
| Without | 17 | 2 | 81 | 6 |

Of the 81 cases without a forward-pointing marker that were followed by prose, only 3 contained an enumerating marker, while the other 78 resolved in the same sentence.

An earlier tally defined false positives strictly as matches not followed by a list, which produced a 67% rate. Reviewing the concrete examples refuted that definition because prose goes stale in the exact same way when headings follow:

```
次の3つの命名規則がよく使われます。

### DNSサブドメイン名
```

Adding a fourth convention makes 次の3つ inaccurate. Whether the counted elements are formatted as list items or headings does not change the failure mode; what matters is whether the count references content located elsewhere.

### Consequences

Flagged documents in the reference corpus fell from 112 to 67, and the golden-test case is no longer flagged.

Defining a rule's scope requires deriving the trigger condition from the failure mode the rule prevents. M2 exists to prevent stale prose counts when items are added or removed, a risk that arises only when the count and the counted items can be modified separately. Testing solely for a following list captured only a subset of that condition.

The English rule applies the same structure, pairing `following`, `below`, and `these` as forward-pointing cues with `first`, `second`, and `one is` as enumerating markers. Because the English reference corpus was not classified in the same way, these lists were transferred from the Japanese analysis rather than measured independently.
## D-46 Document types define target section scale without enforcing lint rules

### Context

Previously, document type definitions specified which sections to include and what question each section should answer, without indicating expected section length or composition. Writers had to decide section sizing on their own, producing uneven proportions across documents.

### Decision

Each section definition may include an optional `scale` field, which `plot` and `brief` output as structural guidance.

This field is not a lint rule, so `check` ignores it completely.

Rather than prescribing absolute character counts, it describes relative length ordering between sections and the expected balance of prose and lists within each section.

### Rationale

Section sizes were measured across 221 READMEs from prominent open-source repositories. An initial sample of 240 files included 19 Chinese READMEs, which fall outside the languages this tool targets and were excluded.

| Section | Count | Median characters | Interquartile range | Bullet lines | Prose lines |
|---|---|---|---|---|---|
| License | 96 | 212 | 109 to 452 | 0 | 2 |
| Documentation | 91 | 349 | 171 to 854 | 0 | 1 |
| Contributing | 157 | 386 | 202 to 766 | 0 | 2 |
| Install | 203 | 455 | 186 to 954 | 0 | 3 |
| Usage | 72 | 480 | 211 to 920 | 0 | 2 |
| About | 32 | 668 | 403 to 969 | 0 | 3 |
| Configuration | 54 | 739 | 327 to 1568 | 0 | 7 |
| Features | 78 | 1032 | 495 to 1815 | 6 | 2 |

Median lengths span roughly five times from License to Features, while both the relative ordering and the internal composition remain consistent: Features is the only section driven primarily by bullet lists, and Configuration contains the highest number of prose lines.

**Section length cannot serve as a lint rule because quartiles span 2.5 to 3 times the median.** Human-authored documentation varies too widely to form separable distributions, ruling out a reliable threshold. Candidate metrics rejected on the same grounds appear in D-43 and under `[rejected]` in `corpus/baselines.toml`.

Requiring a code block in installation instructions is also unsupportable. Out of 203 Install sections, only 100 include a code block (49%); the remainder link to external wikis, describe build workflows in prose, or list downloadable binaries.

### Measurement errors corrected after the first pass

The initial measurement pass suffered from methodological errors that skewed section counts and medians.

| Error | Impact |
|---|---|
| Counting sections with nearly empty bodies | Parent sections whose real content resided in subsections entered the dataset |
| Matching headings via substring search | `What's New` was misclassified under About |
| Retaining Chinese READMEs | Documents in an unsupported language entered the dataset |

Correcting these issues reduced the About sample from 49 to 32 sections and shifted the median length of Features from 731 to 1032 characters. The measurement script is stored at `research/structure/measure_granularity.py`.

### Consequences

Only `readme` defines `scale` values, because no other document types have been measured. A unit test restricts the set of types providing scale metadata strictly to `readme`.

Another test verifies that every `scale` entry supplies both English and Japanese text so neither language's output omits the guidance.

Subtypes for library versus application READMEs were not introduced. Corpus analysis showed no distinct clusters: only 10% of READMEs include an API section, 14% show a package-manager installation command, and 56% match neither pattern, indicating a continuous spectrum of section compositions rather than discrete variants.

## D-47 Add a document type for staged proposals and decouple section presence from heading level

### Context

Previously, `design`—modeled on the Rust RFC template—served as the sole document type for technical proposals.

Proposals for incrementally rolled-out features impose distinct operational requirements. Kubernetes Enhancement Proposals (KEPs), for instance, must address test plans, graduation criteria, rollback paths, version skew, and monitoring before a staged release can proceed.

### Decision

Introduce an `enhancement` document type modeled on the KEP template.

Make Summary, Motivation, Goals, and Proposal required sections.

Evaluate section presence independent of heading depth, while restricting section-order validation to top-level headings.

### Rationale

A corpus of 265 published KEPs was analyzed across 19 SIGs, capped at 25 documents per SIG. Files still containing unmodified template boilerplate were removed, eliminating 212 of the 402 initial candidates.

| Section | Presence rate |
|---|---|
| Summary | 98% |
| Motivation | 95% |
| Goals | 94% |
| Proposal | 94% |
| Graduation Criteria | 92% |
| Implementation History | 91% |
| Non-Goals | 87% |
| Risks and Mitigations | 77% |
| Test Plan | 76% |
| Design Details | 71% |
| Alternatives | 71% |
| Production Readiness Review | 61% |
| Version Skew Strategy | 58% |
| Upgrade / Downgrade Strategy | 57% |
| Drawbacks | 53% |
| User Stories | 39% |

Because omitting any single required section triggers a diagnostic, the required subset was selected using cumulative trigger rates rather than individual section frequencies.

| Required sections | Trigger rate |
|---|---|
| Summary | 2% |
| + Motivation | 6% |
| + Goals + Proposal | 9% |
| + Non-Goals | 15% |
| + Graduation Criteria + Test Plan | 29% |

Selecting the 9% configuration aligns the false-positive rate with the other document types.

Operational sections remain optional while retaining their guiding questions and descriptions so `plot` and `brief` continue prompting authors to consider them, following the approach established in D-31 and D-32.

### Decoupling section presence from heading level

When first evaluated against the corpus, the new document type triggered diagnostics on 262 of 265 KEPs (98%).

The cause was heading depth: KEPs nest `Goals` beneath `## Motivation` as a `###` subheading, whereas section matching inspected only top-level headings.

**Heading depth is a structural formatting choice rather than a semantic absence.** Placing goals inside the motivation section reflects how an author groups related ideas, not that goals are missing.

D-33 had rejected matching lower-level headings out of concern that a subheading inside one section might match a different section definition and distort order checks.

Separating presence checks from order checks eliminates that conflict. Presence matching scans headings at every depth, while order validation examines top-level headings exclusively, since relative ordering between a nested subheading and a top-level heading is undefined.

After this separation, the trigger rate on `enhancement` dropped from 98% to 8%.

### Consequences

Trigger rates declined across all existing document types as well.

| Document type | Evaluation corpus | Trigger rate |
|---|---|---|
| `readme` | 240 READMEs | 4% |
| `design` | 200 Rust RFCs | 8% |
| `decision` | 190 ADRs | 7% |
| `enhancement` | 265 KEPs | 8% |
| `howto` | 41 Kubernetes task pages | 0% |

The 11 MADR documents previously set aside in D-33 pass under the separated logic; they nest consequences under `Decision
Outcome`, representing a hierarchy choice rather than an omission.

D-33 also noted that splitting document types by template was the alternative to relaxing heading-level matching. Introducing `enhancement` implements that alternative as well, resulting in both changes being adopted.

The document-type decision tree gains a branch that distinguishes `design` from `enhancement` based on whether the feature rolls out in stages. A test enforces that every defined document type remains reachable in the decision tree.

## D-48 Align README headings with convention and restrict M2 counts to the enclosing section

### Context

Applying the README granularity analysis from D-46 to this repository's own README exposed a naming mismatch.

Five of the repository README's seven headings barely appeared across the 221 notable open-source READMEs.

| Repository heading | Frequency across 221 READMEs |
|---|---|
| `Installing` | 1% |
| `Using it` | 0% |
| `How it is built` | 0% |
| `Layout` | 0% |
| `State` | 0% |
| `Documentation` | 25% |
| `License` | 41% |

Readers struggle to locate standard information when headings use unfamiliar labels.

The `Status` section suffered from a separate maintenance issue: the same status table was duplicated in three places—`CLAUDE.md` and both README files—and the README copies had drifted out of sync, showing 8 rows instead of 13 and omitting `plot`, the glossary, and the release workflow.

### Decision

Rename the headings to match open-source conventions: `Install`, `Usage`, `How it works`, and `Status`.

Move `Layout` into `development.md`, because repository directory structure is contributor documentation.

Remove the duplicated `Status` table from both READMEs and replace it with a pointer to `CLAUDE.md`.

### Rationale

The replacement names reflect the dominant conventions in the 221-README corpus: `Install` (41%), `Usage` (33%), and `Documentation` (25%).

A `Layout` section enumerating repository paths appeared in only 1 of the 221 READMEs; prospective users do not rely on internal file trees when evaluating adoption.

Reducing `Status` to a short reference eliminates synchronization drift across three copies by maintaining a single canonical source.

Although `Usage` measures 1,052 characters against a corpus third quartile of 920, the maintainer elected to leave it as written, consistent with D-46's principle that section scale is guidance rather than an enforceable rule.

### Fixing an M2 false positive

Editing the Japanese README uncovered a false positive in the M2 rule condition introduced in D-45:

    部分ごとの状況は CLAUDE.md にある。
    ここに写しを置くと古くなる。実際に、取り除く前は5つの部分が遅れていた。

    ## ライセンス

Because a heading appeared immediately afterward, the rule interpreted the numeric count as referencing upcoming items. In reality, `## ライセンス` begins an unrelated sibling section; the previous section had simply ended.

**A numeric count can refer only to content nested within its own section.** A subsequent heading triggers the rule only when its heading level is deeper than the heading enclosing the count.

In the reference corpus, this distinction produces 1 case in each direction, so corpus frequency alone is inconclusive. The justification rests on scope semantics: any rule that flags a retrospective count solely because it appears in a section's closing paragraph is flawed regardless of how seldom it fires.

The fix is implemented consistently across all three codebases—Rust, the textlint preset, and `research/mcheck.py`—without changing the golden test counts.

### Consequences

Running the doctype evaluation tooling against this repository's own documentation was what surfaced the heading drift. Measurement infrastructure does not automatically improve existing prose; applying it to the project's own files requires deliberate follow-up work.

Duplicating tables across multiple files is avoided: between `CLAUDE.md` and the README, one document serves as the single source of truth and the other links to it.

## D-49 Keep Hugo for the documentation site because Zensical lacks native multilingual builds

> D-60 supersedes this decision: arranged differently, the documents ship both languages from one Zensical build.


### Context

A proposal evaluated migrating the documentation site to Zensical, a Rust-and-Python static site generator built by the creators of Material for MkDocs.

The repository builds English and Japanese documentation in a single pipeline, configuring `defaultContentLanguage` for English and mapping `[languages]` to `content/en` and `content/ja`.

### Decision

Continue building the documentation site with Hugo.

### Rationale

Zensical does not support multiple languages within a single build, as its documentation explicitly notes:

> Zensical only supports setting a canonical language for the entire project.

Because `docs_dir` accepts only a single directory path and the site language is configured globally, switching languages requires manual links pointing to separately built sites.

Plugins do not close this gap either. As of version 0.1.1, Zensical's documentation specifies that it neither executes arbitrary MkDocs plugins nor exposes the MkDocs plugin API.

The `mkdocs-static-i18n` plugin is absent from Zensical's supported, unsupported, and planned lists, and configuration blocks for unlisted plugins are silently ignored. Although a Module API is planned, it will target the paid Spark tier before broader release.

On the roadmap, `Language organization` and `Language publishing` do not appear under `Now available`, `In development`, or `Up next`, and the roadmap explicitly disclaims any committed timelines or priority order. Project updates also state that Zensical will remain on 0.x releases while its module architecture matures.

### Findings from a prototype evaluation

Version 0.1.1 was installed and tested locally to determine whether migration was viable. The trial uncovered two undocumented behaviors alongside other technical details, recorded here in case the migration is revisited.

| Evaluation area | Finding |
|---|---|
| Publishing under a subpath | Supported; generated links are relative, requiring no base-path option |
| Language-selector configuration key | `[[project.extra.alternate]]`; omitted from official documentation |
| `site_dir` | Must reside inside the project directory; external paths are rejected |
| Custom front matter | Preserved intact, leaving `doctype` unaffected |
| Build performance and size | 0.26s build time, producing 592K of output versus Hugo's 796K |

Splitting the site into two separate projects—each with its own configuration under `docs/en` and `docs/ja`—works technically. Both builds succeed and emit the appropriate `<html lang>` attribute for each language.

### Reasons for declining the migration

Maintaining two separate projects would require duplicating the `nav` structure across two configuration files, directly contradicting the single-source principle established in D-48.

Although Zensical offers Material-style visual polish, built-in search, and the removal of 57 lines of custom layouts, those gains do not outweigh unscheduled multilingual support, an indefinite 0.x release phase, and the absence of plugin extensibility prior to the Module API.

This decision can be revisited once i18n enters the roadmap's active status table.

### Consequences

The no-external-theme policy in `docs/hugo.toml` remains in effect, along with the four custom layout templates totaling 57 lines.

Client-side search remains absent as well: although Zensical generates a `search.json` index automatically, gaining search does not justify manually stitching together two single-language builds.

## D-50 Existing rules separate AI-authored documentation in Japanese but not in English

### Context

Addressing the gap identified in T21 required evaluating genuinely AI-authored documentation whose provenance could be confirmed from git history: repositories where 60% or more of recent commits include `Co-Authored-By: Claude`.

Separate corpora were gathered for each language, totaling 140 English documents and 150 Japanese documents.

### Decision

Add no new lint rules, as the existing rules already separate AI-authored text from human writing in Japanese.

In English, the gap postulated in T21 does not materialize in empirical data, while in Japanese the existing rule set already addresses it.

### Rationale

Across the 140 AI-authored English documents, the four work-note patterns (`structure/work-note`) appear at 1%, compared with 0% in human READMEs. The four candidate patterns show no separation either, and 注意書き occurs at a higher rate in human-authored documents.

In Japanese, by contrast, existing rules differentiate cleanly across three corpora ordered by confidence in their authorship attribution.

| Corpus | Authorship provenance | Documents |
|---|---|---|
| AI-authored READMEs | Confirmed from commit history | 37 |
| Japanese READMEs from GitHub | Unverified; D-44 detected AI contamination | 150 |
| Reference corpus | Professional translations | 150 |

| Rule | AI-authored | GitHub | Reference |
|---|---|---|---|
| `register/rare-wago` | 70% | 34% | 14% |
| `glossary/variant` | 64% | 45% | 12% |
| `register/prefer-katakana` | 43% | 34% | 30% |
| `maint/numbered-heading` | 13% | 10% | 1% |

**All four rules rank the three corpora in the exact order of their authorship certainty.**

The GitHub corpus flagged as mixed in D-44 falls consistently between the confirmed AI-authored set and the human reference set. Because all three datasets were assembled independently, this monotonic alignment corroborates both findings.

### Controlling for document genre

Before controlling for document type, observed ratios appeared substantially larger.

| Rule | Uncontrolled | Genre-controlled |
|---|---|---|
| `register/rare-wago`, against the reference corpus | 13.6x | 2.1x |
| `maint/numbered-heading`, English, against human READMEs | 6.3x | 1.7x |

In English, the AI-authored sample contained a higher proportion of `docs/` pages, whereas the human baseline consisted solely of READMEs. Without genre matching, a document-type difference would nearly have been misattributed to AI authorship. Comparisons must therefore pair documents of the same genre.

### Corpus defects found through manual review

Inspecting files directly prior to running measurements uncovered sampling flaws in the English dataset.

| Defect | Scope |
|---|---|
| Language filter checked only for kana | 23 Korean and 3 Chinese files were misclassified as English |
| Agent instruction files | 42 of 200 files (21%): orchestrator runbooks and `.memory/` records |

Agent instruction files are intentionally written as notes directed at an automated agent rather than user-facing documentation, placing them outside the target genre. Both filters were applied to the Japanese collection so all 150 files are Japanese documentation with instruction files removed.

### Consequences

This result provides independent confirmation for D-28's decision against implementing English style rules: across 140 AI-authored English documents, none of the evaluated patterns separate AI prose from human prose.

In Japanese, the existing rules already distinguish the corpora effectively, so no additions are warranted.

These findings remain subject to methodological limitations. Every sampled document was committed to a public repository with human review in the loop, so unreviewed draft notes do not appear in the data. Additionally, authorship share is computed over the last 100 commits rather than a repository's full history, and six retained repositories contain fewer than 20 commits, making their commit-share estimates weak evidence.

## D-51 Adopt the neon prose style as this repository's baseline

### Context

Commit 7d07fc5, dated 2026-11-24, rewrote 26 files in this repository. Gemini (neon) performed the rewrite as a wholesale style conversion: opening paragraphs became definitional sentences, headings became nominal phrases, paragraphs stopped being hard-wrapped, and native Japanese vocabulary shifted toward loanwords and Sino-Japanese compounds. Median sentence length rose from 31 to 42 characters and median body line length from 33 to 91.

The pre-rewrite prose satisfied the existing thresholds. The rewritten prose exceeded several Japanese thresholds while the English side improved, dropping from 25 positional findings to 1.

The table below places the rewritten prose against the measured human and AI ranges in `corpus/baselines.toml`.

| Metric | Human native | AI, 4 models | Before | neon |
|---|---|---|---|---|
| renyo_te_ratio | 1.79–2.00 | 3.62–15.94 | 1.42 | 9.00 |
| renyo_per_1k | 2.29–2.71 | 4.81–6.75 | 2.48 | 4.60 |
| kango_ratio | 0.326–0.397 | 0.455–0.519 | 0.456 | 0.550 |
| mattr100 | 0.569–0.581 | 0.629–0.665 | 0.585 | 0.611 |
| demonstrative_per_1k | 5.69–6.47 | 1.38–3.39 | 8.14 | 5.72 |
| keishiki_meishi_per_1k | 11.10–11.16 | 4.99–6.95 | 10.71 | 8.84 |

`renyo_te_ratio` lands in the middle of the AI range and `kango_ratio` exceeds it. `demonstrative_per_1k` moved into the human native range.

### Decision

Adopt the neon style as the baseline for this repository's documentation. Confine threshold relaxation to the project-level override in `.suikou/profile.toml` and leave the built-in `oss` profile unchanged, so no relaxed threshold reaches a user's document.

Two rule-precision fixes do reach users, deliberately. `register/rare-wago` now exempts tokens whose surface is entirely katakana, and `structure/missing-section` now accepts `事前準備` as the prerequisites section. Both only reduce false positives.

Derive the thresholds from the measured maximum across this repository's nine Japanese documents plus roughly 3% of headroom, rather than from `suikou baseline` directly. The Tukey upper fence that `baseline` applies (Q3 + 1.5×IQR) finds outliers within a corpus; it does not set a style baseline, and over nine samples it lands far above the maximum. For `ja.renyo_te_ratio` the calibrated 23.21 is 1.8 times the measured maximum of 12.75 and exceeds even the top of the measured AI range at 15.94, so adopting it would stop that metric detecting AI prose entirely.

Leave `ja.list_ratio` and `ja.prose_ratio` at their defaults. Measured at 0.167 against a default of 0.25 and 0.870 against 0.75, neither produced a single finding. Relaxing a metric that never fired would be relaxation without evidence.

Do not relax `ja.demonstrative_per_1k`. `baseline` refuses to calibrate it, reporting that the derived bound falls outside the value range and could never fire. The default of 4.5 stands, and demonstratives were added to the three documents that fell below it.

Do not change the English rules. The rewrite improved the English side without any rule change.

### Rationale

Recalibrating the built-in thresholds from the neon measurements is rejected. Doing so would set `renyo_te_ratio` to 23.21, placing the entire measured AI range of 3.62–15.94 below the threshold, and `kango_ratio` behaves the same way. Those two metrics would stop detecting AI prose, which changes what the tool claims.

The adopted thresholds and the detection power each one costs are below.

| Metric | Default | Measured max | Adopted | AI, 4 models | Detection |
|---|---|---|---|---|---|
| ja.renyo_te_ratio | 3.0 | 12.75 | 13.2 | 3.62–15.94 | upper part of the range survives |
| ja.renyo_per_1k | 4.0 | 7.16 | 7.4 | 4.81–6.75 | lost |
| ja.mattr100 | 0.60 | 0.6235 | 0.64 | 0.629–0.665 | mostly lost |
| ja.kango_ratio | 0.52 | 0.5871 | 0.59 | 0.455–0.519 | lost |

For `ja.renyo_per_1k`, `ja.mattr100`, and `ja.kango_ratio` the loss is unavoidable: the measured maximum already sits inside or above the AI range, so any threshold admitting this style sits there too. `CLAUDE.md` carries a 連用中止 density of 7.16, higher than any of the four models measured. That loss is accepted knowingly. `ja.renyo_te_ratio` is the exception, because its measured maximum falls inside the AI range, so adopting 13.2 preserves detection above that point.

Hand-setting per-doctype values under `[doctype.*]` is also rejected. The log, design, howto, overview, and readme doctypes each have exactly one sample in this repository, so values derived from them would overfit. D-41 introduced per-doctype adjustment on the strength of 240 READMEs and 652 reference documents, not one file. The threshold at which the tool refuses its own calibration must not be circumvented by hand.

Three false positives were corrected alongside the adoption. `register/prefer-katakana` fired 27 times on `検査→テスト`, but `検査` here denotes the lint inspection while `テスト` denotes `cargo test`, so the substitution would introduce an error. `register/rare-wago` flagged `糸`, the lexeme of `イト`, after the dictionary split `トレイト` into `トレ` and `イト`; the existing guard excluded only single-character katakana, letting two characters through. Widening the guard also exempts native Japanese words spelled in katakana, but measurement found that trade to be near-free: across 13 formal nouns and common native words, standalone occurrences numbered 1 in 798 professional Japanese translations and 0 in 150 AI-authored Japanese documents. The single hit is `ヒト` in a physiology context, where it names the species by scientific convention. Formal vocabulary (`否`, `留まる`, `内訳`) and writing-domain vocabulary (`表記ゆれ`, `書き出し`) were also false positives, because the reference corpus consists of Japanese translations of Kubernetes, MDN, and Vue — web documentation that is thin in both registers.

Not every flagged word became an allow entry. Each was counted against the 798-document reference corpus, and words absent from it were replaced instead: `改める` (0) became `変更する` (255), `上がる` became `増加する` (45), and `取りこぼし` (0) became `見落とし` (4). `改める` and `上がる` belong to the body-motion class that step 6 of CLAUDE.md's vocabulary procedure names. Minority spellings were normalized too: `保守` (2) to `メンテナンス` (17) and `書式` (4) to `フォーマット` (11), and both left the allow list. `食い違う` is absent from the corpus but appears in 12 places, so its replacement was deferred and recorded in `TASKS.md`.

`structure/missing-section` collided with nominal-phrase headings. neon renamed the prerequisites section to `事前準備`, which was absent from the synonym list, so `事前準備` was added. The header of `structure.toml` already records the same principle for `register/prefer-katakana`: a document written the way the tool advises must not be rejected by another of its rules.

Per-paragraph measurement is deferred to separate work. Measured at a paragraph threshold of 0.64, `ja.kango_ratio` separates the corpora 4.3-fold, flagging 3.6% of pre-rewrite paragraphs against 15.5% of neon's. `ja.renyo_te_ratio` cannot work per paragraph: the `MIN_TE_FOR_RATIO` gate yields a value for only 38 of 562 paragraphs. `ja.renyo_per_1k` is measurable but cannot localize, because the excess spreads across half the paragraphs. `TASKS.md` carries the detail.

## D-52 Separating the heading check from the body check and ruling on chapter-title form

### Context

The investigation started from a question: do metrics such as the kango ratio apply to headings? They do not. `body()` in `markdown.rs` joins prose and list items only, so the document metrics and the register rules never see a heading. `maint/time-dependent` did reach headings, but only because the `m6.extend` call sat outside the `match b.kind` — a side effect of where the lines landed rather than a design.

`glossary/defined-name` carried a different defect. No call to `check_defined` existed anywhere in the workspace, so the rule read neither the body nor the headings. Unit tests existed, the severity was defined as error, and both `tuning.md` and `writing.md` pointed users at `.suikou/defined.toml`, akin to a documented feature with no implementation behind it. The rule still never fired.

Chapter-title form had no rule in the implementation and no convention in the documentation. `skills/ja-style/SKILL.md` said that procedure documents and skills end their headings in a verb, a clause that draws no distinction between heading levels. Seven of that file's eight chapter titles ended in a predicate as a result, making it the only document in the repository written that way.

Chapter titles ending in a predicate, measured with `examples/structure_rate.rs`:

| Corpus | Chapter titles | Predicate ending | Documents that fire |
|---|---|---|---|
| `pro_ja` (798 documents by native Japanese authors) | 2783 | 3.34% | 8.0% |
| `adrs_ja` (123 published ADRs) | 897 | 1.78% | 4.9% |
| `howto_ja` (200 procedure documents) | 1174 | 11.16% | 24.5% |
| `ai_docs_ja` (150 AI outputs) | 879 | 6.37% | 14.7% |

### Decision

Rules that read heading text move into `crates/suikou-core/src/headings.rs`, which opens with a table of which layers read headings and which do not. The heading judgments for `maint/numbered-heading` and `maint/time-dependent` move there, and `glossary/defined-name` is wired to both the body and the headings.

`structure/heading-form` is added, emitting a warning when a chapter title ends in a predicate. Its scope is whatever `structure::sections` returns, and it runs on Japanese documents only. It is off for the `howto` and `log` doctypes, on for `decision`, and on for documents that declare no doctype.

One rule id yields one finding. For a rule that reads both the body and the headings, the heading side returns positions and the body side folds them into a single finding.

The predicate-ending rate must never become a document metric, because the human and AI distributions do not separate.

### Rationale

A figure that does not separate humans from AI still grounds the rule. `pro_ja` sits at 3.34% against `ai_docs_ja` at 6.37%, a gap too narrow to judge style by. The rule therefore detects deviation from the convention that dominates the reference corpus, not AI authorship — the same footing as `register/rare-wago`, which compares native-word frequency against that corpus (D-26). Leaving the distinction out of the documentation would invite a later attempt to tell human from AI prose with this number, analogous to the mistake D-08 records for external effect sizes.

It does not go into the `[rejected]` section of `corpus/baselines.toml`. That section lists metrics, not rules, and an entry there would read as a prohibition on the rule itself.

English gets no such rule. Of 2842 English chapter titles in `pro_en`, 9.1% open with a gerund, against 5.8% in `ai_docs`, and imperatives fall below both. English draws no line between a noun-phrase ending and a predicate ending, so there is no form to judge. This matches the conclusions of D-28 and D-50, where the register rules failed to transfer to English.

Scope stops at chapter titles because a predicate ending is a legitimate form below that level: 13.04% in `pro_ja`, 13.12% in `howto_ja`, 6.29% in `adrs_ja`, and 22.80% in `ai_docs_ja`, concentrated in procedure steps and prohibitions. For native authors that is 3.9 times the 3.34% measured on chapter titles. Reaching below the chapter level would manufacture false positives in bulk. For instance, `変更を一つずつ適用する` in this repository's own tuning guide is correct as written.

The `howto` doctype is exempt because its 24.5% firing rate runs far past the 10% that `tuning.md` treats as a fit. The headings behind that rate are operations. For example, `テーブルを作成する` and `データをダウンロードする` each name one step the reader performs, and a chapter of a procedure document is one operation. This is a distribution difference between doctypes, not a misfitted threshold.

The `log` doctype is exempt too, on the strength of this repository's `docs/content/ja/decisions.md`, where 49 of 50 chapter titles (98.00%) end in a predicate because the form states each decision in one sentence; no external corpus confirms it. Its sibling `TASKS.md` reaches only 2 (6.06%), since those titles close with `（済み）` and trim to a noun phrase. The design stage cited 27 of 32 in `TASKS.md`, a count of headings ending in a punctuation token rather than a predicate — one doctype carries two conventions.

The `decision` doctype is not exempt. The first design exempted it, but the evidence did not hold. This repository's `decisions.md` declares `doctype: "log"` in its front matter, so its 49-of-50 predicate-ending chapter titles are the evidence for the `log` exemption. A published ADR puts one decision in one file and carries the decision statement in the level-one title, similar to the shape Nygard describes, which `structure::sections` drops, leaving noun-phrase section names such as `背景`, `決定`, and `採用理由` to be judged. The 4.9% rate for `adrs_ja` does not come from decision statements and sits inside the target. Writing a `reason` into a built-in profile that the evidence contradicts is something `CLAUDE.md` forbids.

Documents with no declared doctype are in scope, because per-doctype exclusions engage only once a doctype resolves. `structure/long-paragraph` and `structure/lead-opener` already run regardless of doctype, and this follows them. An undeclared procedure document consequently draws findings at the 24.5% rate, and either declares its doctype or turns the rule off in `.suikou/profile.toml`.

The exclusions go into both `oss.toml` and `service.toml`. Writing them into one would make the two built-in profiles differ in which rules run rather than in which thresholds apply — a kind of divergence that did not exist through v0.2.0.

The one-finding-per-rule constraint comes from the Markdown output. `to_markdown` emits a `### message — rule_id (n)` section per element of `local`, so two findings under one id print the rule explanation twice, against `CLAUDE.md`'s requirement that each rule explain itself once, and the 20-position cap applies once per producer for a total of 40. Hence the heading side returns positions only for `maint/time-dependent` and `glossary/defined-name`.

The call site is `check::evaluate_with_glossary`, not the CLI. `check::evaluate` is the library entry re-exported from `lib.rs`, and placing the call in the CLI would drop `maint/numbered-heading` for library users.

Wiring `glossary/defined-name` changes behavior for downstream users who keep a `.suikou/defined.toml`: an error-severity rule fires for the first time. It counts as a fix even so. With `tuning.md` and `writing.md` both pointing users at that file, a rule that reports nothing is a defect.

### Consequences

Five findings landed in `skills/suikou/SKILL.md` and seven in `skills/ja-style/SKILL.md`, and all twelve headings were rewritten as noun phrases. Redeclaring `skills/suikou/SKILL.md` as `howto` would exempt it, but the `howto` doctype requires a prerequisites section and `structure/missing-section` would fire. Rewriting the headings was chosen over changing the doctype.

The heading convention in `skills/ja-style/SKILL.md` was rewritten to key on heading level rather than on document kind.

The golden test calls `rules::check_all` directly and reconciles its M3 count against the reference implementation, so it now concatenates the result of `check_numbered`. The expected values in `tests/golden/expected/rules.json` are unchanged, because the judgments are unchanged.

Adding the convention to `suikou brief` was deferred. `brief.rs` leaves out M2, M3, and M4 deliberately, and a test pins that. The cost is that generated documents keep tripping a warning the generator was never told about. `TASKS.md` records it.

`.suikou/defined.toml` was not created. Registering the project's own names, and exempting defined names from the vocabulary-selection procedure, remain untouched. That heading lines count toward the `ja.list_ratio` denominator is also undocumented. `TASKS.md` records both.

## D-53 Pre-generation instructions control the amount, and overshoot cannot be judged on a single document

### Context

The generation-time intervention design diagnosed the pre-generation layer as empty. Three experiments tested that diagnosis.

The setup fixed 20 specifications — a title and the facts to include — and varied only the style instruction. Sonnet wrote the drafts. Each condition produced 15 documents as matched pairs, measured with `examples/draft_findings.rs` against the built-in `oss` thresholds.

The first experiment added two behavioural instructions to `brief`, aimed at `ja.mattr100` and `ja.demonstrative_per_1k`. It found no effect: of 15 matched pairs, 5 moved the intended way for each metric.

Saturation explains it. The `brief` of the day already carried both metrics to human levels.

| Metric | AI, no instruction | brief only | Human |
|---|---|---|---|
| `ja.mattr100` | 0.622 | 0.5633 | 0.569–0.581 |
| `ja.demonstrative_per_1k` | 1.977 | 4.2337 | 5.685–6.469 |
| `ja.prose_ratio` | 0.392 | 0.9334 | 0.816–0.847 |
| `ja.list_ratio` | 0.350 | 0.1364 | 0.159–0.172 |

`ja.mattr100` already sat inside the human range, leaving nothing to improve. `ja.prose_ratio` exceeded the human ceiling and `ja.list_ratio` fell below the human floor. Without ever printing a metric name, `brief` had moved all four metrics to the human side. The side effect D-10 recorded once holds far more broadly than that record suggests.

The second experiment added an instruction against the 中止法 — continuing a sentence by putting its predicate in the conjunctive form. The wording was "do not continue a sentence by putting the predicate in the conjunctive form; end it with a full stop". The effect was large: `ja.renyo_per_1k` fell in 14 of 15 matched pairs.

It also overshot. The condition median of 1.3405 sits below the 2.289 floor of `human_native`.

Individual documents breaching that floor are not evidence of the overshoot. Nine of the 15 landed below 2.289 and three reached 0.000, but 338 of 693 professional Japanese documents (48.8%) also sit below 2.289 and 121 (17.5%) sit at exactly 0.000. Humans do write technical documents that never use the conjunctive form. For instance, the 5th percentile of the metric across those 693 documents is itself 0.000. Only the condition median supports the claim of overshoot.

The third experiment weakened the same instruction to "do not overuse" and "once in a sentence is fine". The source recommendation says "avoid writing that overuses it", so the second experiment had overstated it.

The three conditions line up:

| Metric | Baseline | "do not continue" | "do not overuse" | Human |
|---|---|---|---|---|
| `ja.renyo_per_1k` | 5.1282 | 1.3405 | 3.0303 | 2.289–2.711 |
| `ja.renyo_te_ratio` | 3.0000 | 2.0000 | 2.5000 | 1.79–2.00 |
| `ja.te_per_1k` | 0.8881 | 1.1806 | 1.0277 | 0.917 |
| `ja.mattr100` | 0.5708 | 0.5444 | 0.5611 | 0.569–0.581 |
| `ja.kango_ratio` | 0.5486 | 0.5500 | 0.5273 | 0.326–0.397 |

Every metric ordered itself by the strength of the instruction.

### Decision

Pre-generation instructions control the amount. Changing the strength of the wording moves the target metric and its side effects proportionally.

Numeric targets do not go into instructions; behaviours do. "Keep it under 2.7 per thousand characters" is not obeyed. "Where `〜し、` stacks, end the sentence" is.

Overshoot is judged on the condition median. No lower bound goes on a single document: `check` looks at one document and cannot see the distribution of a set.

No mechanism measures during generation and feeds the result back into the instruction. Choosing the wording is enough.

### Rationale

The claim that the amount is controllable rests on the ordering in the third experiment. `ja.renyo_per_1k` runs 5.1282, 3.0303, 1.3405; `ja.te_per_1k` runs 0.8881, 1.0277, 1.1806; and the side effect `ja.mattr100` runs 0.5708, 0.5611, 0.5444. Instruction strength is the only variable.

Substitution is observable too. Where the conjunctive form was forbidden, `ja.te_per_1k` rose: the model reached for the te-form instead of the connective it had lost, analogous to a river finding another channel. `ja.renyo_te_ratio` consequently landed on 2.00, the ceiling of the human native range.

Keeping numbers out of instructions follows the literature. A neuro-symbolic verification study reports that GPT-4.1 estimates the word count rather than counting it, with one 540-word requirement answered in 239 words, and total word count among the most violated constraints. LIFEBench measures 26 models and puts the best average Length Score at 75.4.

Strength, however, does carry. That is the finding of the third experiment: the model cannot count, yet the force of the wording maps continuously onto the quantity it produces.

The normative basis for instructing against the 中止法 is 公用文作成の考え方, the 2022-01-07 recommendation of the Council for Cultural Affairs. It says to avoid writing that overuses the connective particle が or the 中止法, and gives the reason that sentences become shorter and clearer. `CLAUDE.md` accepts either a measurement or a documented style-guide rule as grounds, and this repository already cites that recommendation in `structure.rs` and `metrics.md`.

The same recommendation points the other way on Sino-Japanese versus native vocabulary. For public-facing writing it calls Sino-Japanese stiff and slow to grasp and prefers native verbs. For administrative and specialist documents it says Sino-Japanese is the more precise and formal choice. `register/rare-wago`, which pushes away from native vocabulary, matches the second case — and that is the grounds for confining the tool to technical documents in order to gain precision.

Leaving single documents without a lower bound follows from the distribution across 693 professional Japanese documents. Using the `human_native` range of `corpus/baselines.toml` as a per-document bound fires on 32.5% to 70.6% of human writing.

| Metric | `human_native` | Below | Above | Inside | 5th pct., per document | Median, per document |
|---|---|---|---|---|---|---|
| `ja.renyo_per_1k` | 2.289–2.711 | 48.8% | 41.1% | 10.1% | 0.000 | 2.336 |
| `ja.renyo_te_ratio` | 1.79–2.00 | 47.7% | 38.5% | 13.9% | 0.000 | 2.000 |
| `ja.mattr100` | 0.569–0.581 | 49.1% | 35.2% | 15.7% | 0.501 | 0.570 |
| `ja.kango_ratio` | 0.326–0.397 | 32.5% | 24.0% | 43.6% | 0.258 | 0.349 |
| `ja.prose_ratio` | 0.816–0.847 | 40.5% | 53.2% | 6.2% | 0.392 | 0.863 |
| `ja.list_ratio` | 0.159–0.172 | 43.3% | 55.3% | 1.4% | 0.000 | 0.200 |
| `ja.demonstrative_per_1k` | 5.685–6.469 | 59.9% | 29.9% | 10.2% | 0.000 | 5.035 |
| `ja.keishiki_meishi_per_1k` | 11.095–11.163 | 70.6% | 28.7% | 0.7% | 0.000 | 8.849 |

This is not a property of translated writing. Across 200 Japanese how-to documents written natively, the same floors fire on 24.5% to 92.0%, and the below-floor share for `ja.renyo_per_1k` is 47.5% against 48.8% in the translated corpus.

`human_native` is the span that holds the median of each of three repositories, not the span that holds the value of one document. Five of the 693 human documents fall inside the 11.095–11.163 of `ja.keishiki_meishi_per_1k`. For one metric the range holds 1.4% of the documents.

Rebuilding the bound from per-document quantiles does not catch the overshoot of the second experiment either. The 5th percentile of `ja.renyo_per_1k` is 0.000, and no lower bound fires on a document at 0.000. `ja.list_ratio`, `ja.demonstrative_per_1k` and `ja.keishiki_meishi_per_1k` behave the same way. Single-document values from humans and from overshooting generation scatter across the same range.

The `check` remains defenceless against the failure D-27 recorded, where rewriting to lower a metric degraded the register. The remedy, however, is not a per-document floor. Comparing a condition's median against the human range is the only place that deviation is visible.

### Consequences

Nothing is built to measure during generation and feed instructions. What remains for hooks is table-driven mechanical replacement and the paragraph-level steering the `check` does not do.

The 中止法 instruction goes into no layer. Placed in `skills/ja-style/SKILL.md` as "do not overuse continuing a sentence with a conjunctive predicate; once in a sentence is fine", it drove `ja.renyo_per_1k` from 4.0000 up to 5.9524 — the opposite of its aim — and the share of sentences carrying a relation word fell from 10.5% to 8.0%. Continuing with `〜し、` is itself one way to mark a relation, so the two instructions appear to compete. SKILL.md is the layer with the larger effect (D-56), and the instruction reversed there, so it does not go into `brief` either.

The `overshoot` and `overshoot_guidance` fields added to `Threshold` were removed. No grounds exist for any value in them: `suikou baseline` calibrates one side only because it uses a Tukey outlier fence (D-51), and `human_native` does not transfer to single documents, as above. Keeping the fields would invite the very error measured here, placing a corpus-level aggregate on a single document.

Overshoot detection went into `examples/draft_findings.rs`, which prints the human range from `corpus/baselines.toml` beside each median and names the side that falls outside it.

`ja.kango_ratio` held near 0.53 under all three conditions, far above the human ceiling of 0.397. The 中止法 instruction does not touch it. It is the one metric no pre-generation instruction has moved. For example, the weakened condition reached 0.5273 against a human ceiling of 0.397. Because D-27 records the danger of lowering it directly, the first step is to find whether it translates into a behavioural instruction at all.

Four limits are on the record. The no-instruction column measures the 150 documents of `ai_docs_ja`, not a matched pair generated from the same specifications: model and subject both differ, so the saturation account does not rest on a controlled comparison. Sonnet wrote the drafts; Opus is unverified. One agent wrote five documents in sequence, so learning carries between documents. Fifteen pairs can only settle effects large enough to separate the medians.

In the first experiment the writer revised its own output under one condition while the same operation was denied under the other. Those five pairs were excluded, leaving 15. The experiment measures first drafts, and revision by the writer changes what is being measured.

## D-54 The Sino-Japanese gap is a shortfall of katakana, not a run of Sino-Japanese nouns

### Context

`ja.kango_ratio` is the one metric no pre-generation instruction has moved. It held near 0.53 under all three conditions of D-53, far above the human native range of 0.326–0.397. D-27 records that rewriting toward native verbs in order to lower it degraded the register, so no instruction may target the number directly.

The composition of the gap was therefore measured across 693 professional Japanese documents and 150 AI-written ones, over content words whose word origin the dictionary reports.

| Word origin and part of speech | Human | AI | Difference |
|---|---|---|---|
| Sino-Japanese nouns | 0.3197 | 0.4550 | +0.1353 |
| Loanwords, any part of speech | 0.2347 | 0.1572 | −0.0775 |
| Native verbs | 0.2730 | 0.2307 | −0.0423 |
| Sino-Japanese adjectival nouns | 0.0276 | 0.0067 | −0.0209 |
| Native nouns | 0.1047 | 0.1209 | +0.0162 |

Sino-Japanese nouns rise and katakana loanwords fall. That is the gap.

Numerals sit in the denominator as well. They account for 10.73% of AI content words against 3.51% for humans. Excluding them narrows the median gap from 0.3491 against 0.4578 to 0.3387 against 0.4315, so roughly 15% of the gap comes from numerals in tables and numbered steps rather than from register.

### Decision

No instruction asks for a lower Sino-Japanese ratio. The instruction asks for katakana instead.

The top five pairs of the substitution table go into `brief` at Balanced and Detailed: `一覧`→`リスト`, `記録`→`ログ`, `版`→`バージョン`, `経路`→`パス`, `分岐`→`ブランチ`.

No rule inspects runs of Sino-Japanese nouns.

The definition of `ja.kango_ratio` stays as it is; numerals remain in the denominator.

### Rationale

The grounds for the katakana instruction are per-pair document rates, reproducible with `examples/kata_rank.rs`.

| Pair | Human | AI | Difference |
|---|---|---|---|
| `一覧`→`リスト` | 6.2% | 36.0% | +29.8 |
| `記録`→`ログ` | 6.6% | 34.7% | +28.0 |
| `版`→`バージョン` | 2.9% | 24.0% | +21.1 |
| `経路`→`パス` | 0.3% | 13.3% | +13.0 |
| `分岐`→`ブランチ` | 0.7% | 10.0% | +9.3 |

`検査`→`テスト` (+8.9) and `試験`→`テスト` (+9.0) stay out. Both collapse onto the same katakana word, and D-51 records that the mapping inverts by field: in this repository `検査` names the lint inspection and `テスト` names `cargo test`. A pre-generation instruction would apply mechanically a pair that needs the meaning read first.

The table holds 53 pairs. Writing all of them into the instruction would inflate the output, so the rest stay with the `check`, which reports them with a position. `register/prefer-katakana` carries a position, which is what lets it sit in both layers.

Leaving runs of Sino-Japanese nouns alone follows from an error in the first measurement. Runs of two or more came out at 5.064 against 14.625 per thousand characters, a factor of 2.9. Those were numerals: `256` splits into the three tokens 2, 5 and 6, each a noun of Sino-Japanese origin, so every three-digit number counted as a run of three. With numerals excluded, runs of two or more are 3.576 against 8.477 and runs of three or more are 0.177 against 0.371.

The words behind the remaining runs are not defects either. On the human side they are `構造体定義`, `浮動小数点数` and `支援技術製品`; on the AI side `最終更新時刻`, `加工予定表` and `対応機種一覧`. Both sides are domain terminology, and splitting them produces an error. For instance, breaking `浮動小数点数` into separate nouns leaves a phrase that names nothing. The guidance in `CLAUDE.md` to avoid runs of Sino-Japanese nouns is not supported by measurement.

Leaving the definition alone is a calibration matter. Removing numerals from the denominator would mean recalibrating the values in `corpus/baselines.toml` and the 0.64 threshold of `oss`. `ja.kango_ratio` is an info-level reference value, and the precision gained does not pay for the recalibration.

### Consequences

The katakana instruction does change word choice in a first draft. Fifteen specifications fixed the title and the facts, and six conditions varied one line of `brief`. The protocol and the exact wording of each are in `research/kata_effect/`.

| Condition | Line added | Sino/katakana | `ja.kango_ratio` | `ja.prose_ratio` | `ja.list_ratio` | Characters | Specified words |
|---|---|---|---|---|---|---|---|
| A | none | 14/1 | 0.5135 | 0.8950 | 0.2143 | 439 | kept |
| B | five pairs with arrows | 3/25 | 0.4607 | 0.7567 | 0.3077 | 361 | lost |
| C | an inert line | 8/1 | 0.5306 | 1.0000 | 0.0000 | 395 | kept |
| D | five pairs as a sentence | 1/16 | 0.4818 | 0.7326 | 0.3333 | 389 | lost |
| E | four pairs, `一覧` removed | 1/19 | 0.5044 | 1.0000 | 0.0000 | 340 | lost |
| F | four pairs and a boundary | 3/14 | 0.5000 | 0.8131 | 0.2500 | 339 | kept |

The Sino/katakana column counts both sides of the pairs that were handed over. Word choice moved under B, D, E and F alike: the Sino-Japanese side fell from 14 to between one and three, and the katakana side rose from one to between 14 and 25. No unnatural inflection appeared; the form `ログする` occurs nowhere in the 90 documents. Mechanical replacement would produce it from `記録する`, which is why these pairs stay in the layer that reads the meaning first.

The fall in `ja.kango_ratio` was read wrongly at first. Condition B's 0.4607 looked like the effect of the instruction, yet condition E sits at 0.5044, barely moved. B and D are the conditions whose lists grew; E and F are the conditions whose lists did not. The metric tracks the structural shift. What the substitutions themselves move is the difference between condition F at 0.5000 and condition A at 0.5135, which is 0.0135 — the size one expects from 14 replacements across 15 documents.

The pair `一覧`→`リスト` was moving the structure. Condition E removed only that pair and `ja.list_ratio` dropped to 0.0000, while B and D differ in shape yet both carry the pair and sit at 0.3077 and 0.3333. A word placed in the instruction appears to steer the shape of the output. No other explanation has turned up.

The instruction also reached past the table. Words the specification supplied were replaced through pairs nobody asked for.

| Specified word | A | B | E | F |
|---|---|---|---|---|
| `証票` | 12 | 0 | 0 | 6 |
| `指紋` | 6 | 0 | 0 | 4 |
| `切り戻し` | 6 | 0 | 0 | 5 |
| `保持` | 21 | 15 | 7 | 19 |

Condition B produced `トークン` ten times and condition E produced `キャッシュ` five times. Writing `キャッシュ` for `保持` is wrong: a retention period is not a storage mechanism.

A boundary sentence stopped the spread. Condition F added "do not replace words that are not listed here; keep the words the specification or the design supplied", and every replacement target came out at zero. The specified words survived and only the listed pairs moved.

What ships is condition F minus one pair. `分岐`→`ブランチ` was still handed over in condition F, and the measurement in D-55 removed it from the table. Three pairs remain: `記録`→`ログ`, `版`→`バージョン` and `経路`→`パス`.

That form was measured too, as condition G.

| Measure | Condition A | Condition G |
|---|---|---|
| Sino/katakana | 14/1 | 1/12 |
| `ja.kango_ratio` | 0.5135 | 0.5310 |
| `ja.prose_ratio` | 0.8950 | 0.8647 |
| `ja.list_ratio` | 0.2143 | 0.2308 |
| Median local findings | 5 | 4 |
| Characters | 439 | 428 |

The three pairs moved and the specified words stayed: `証票` 13 times, `指紋` five, `切り戻し` four, `保持` 21, with every replacement target at zero. The structural metrics barely moved.

`ja.kango_ratio` came out at 0.5310, above condition A's 0.5135. No pre-generation instruction has moved that metric, and the statement in D-53 stands. What the katakana instruction achieves is the register of particular words, not a lower Sino-Japanese ratio.

Adding one line to `brief` is therefore not neutral. Besides the metric it targets, each instruction moves the structural metrics its own way: condition C wrote no list at all while condition B rose to 0.3077, and the spread between conditions is wider than the human range of 0.159–0.172.

The result supports the division of layers. Structure belongs to hooks, and instructions in `brief` stay with the choice of words and sentences. If every instruction added to `brief` moves the structural metrics, structure cannot be managed from `brief`.

## D-55 The substitution table was built on a narrower corpus than the reference, and three pairs failed its own criteria

### Context

`research/lexshift/kata_pairs.py` builds the table behind `register/prefer-katakana`. A pair is kept when the two sides together occur at least 20 times, the katakana side outnumbers the Sino-Japanese side at least twofold, and the Sino-Japanese side stays under a ceiling.

Applying those criteria across all 798 documents of the reference corpus puts eight of the 53 shipped pairs outside them. The denominator is the cause: `kata_pairs.py` counted only the 652 files prefixed k8s, mdn and vue, leaving out 94 rustbook files and 52 react files.

`注釈` occurs 141 times in rustbook, meaning a type annotation. The old tally saw 14 occurrences, below the ceiling of 60. Across the full corpus it occurs 155 times against 103 for `アノテーション`.

This repository's `.suikou/register-allow.toml` had already cancelled `分岐` and `走査`, with the reasons "conditional branching, not a git branch" and "scanning a string, not a scan". A user-side setting was covering for pairs that fail the criteria.

### Decision

The denominator is no longer restricted by field. Files are still grouped by prefix, but every group counts.

The ceiling on the Sino-Japanese side becomes a rate rather than a count: 17.9 occurrences per 100,000 content words.

`注釈`→`アノテーション`, `走査`→`スキャン` and `分岐`→`ブランチ` leave the table.

`段階`→`ステップ` enters the table, and this repository cancels it in the allow list.

`分岐` and `走査` leave the allow list, which no longer needs them.

### Rationale

| Pair | Old Sino | New Sino | New katakana | Criterion failed | Source of the increase |
|---|---|---|---|---|---|
| `注釈`→`アノテーション` | 14 | 155 | 103 | ceiling and dominance | rustbook 141 |
| `分岐`→`ブランチ` | 2 | 35 | 21 | dominance | react 29 |
| `走査`→`スキャン` | 8 | 33 | 22 | dominance | rustbook 25 |
| `版`→`バージョン` | 51 | 76 | 477 | old ceiling only | react 7, rustbook 18 |
| `一覧`→`リスト` | 48 | 69 | 1695 | old ceiling only | react 10, rustbook 11 |
| `記録`→`ログ` | 59 | 76 | 285 | old ceiling only | react 13, rustbook 4 |
| `役割`→`ロール` | 54 | 61 | 1545 | old ceiling only | react 3, rustbook 4 |
| `鍵`→`キー` | 60 | 66 | 630 | old ceiling only | react 2, rustbook 4 |

The ceiling exists to exclude polysemous words, so expressing it as a count ties it to corpus size and tightens as the corpus grows. The old 60 was set against 335,958 content words; across 508,182 it corresponds to 91. As a rate, the five pairs from `版` to `鍵` fall inside the criteria, each with katakana outnumbering Sino-Japanese between 3.7 and 25 times.

Per-field reversal does not become a criterion. `役割`→`ロール` has more Sino-Japanese occurrences in three of five fields yet a 25-fold lead overall, and a reversal count would discard it.

`段階`→`ステップ` sits on the boundary, with katakana at 2.01 times the Sino-Japanese side against a floor of 2.0, and with Sino-Japanese ahead in mdn and rustbook.

Boundary pairs are cancelled on the user's side. `段階`→`ステップ` met the criteria and entered the table, yet it fires five times in this repository, always on `段階5` and similar, the unit of a numbered procedure. D-51 records the same treatment for `検査`→`テスト`.

Firing rates moved from 28.7% to 28.1% on human documents and from 76.7% to 75.3% on AI ones, so discrimination falls from 48.0 to 47.2. That is the price of removing three pairs.

### Consequences

Of the three pairs the false-positive reduction design called suspect, only `注釈` left the table. `負荷`→`ロード` stands at 52 against 465 and `応用`→`アプリケーション` at 11 against 920, both well inside the criteria. The suspicion recorded in D-54 rested on how rarely the AI corpus used them, and rarity in one corpus does not make a pair wrong.

`research/lexshift/audit_pairs.py` closes the path by which an allow list hides a defective pair. Given the table, an allow list and a corpus, it lists the pairs that fail the criteria and the pairs an allow list is covering for. It imports the criteria from `kata_pairs.py` rather than restating them.

Across the corrected table of 51 pairs, no pair fails the criteria. All nine pairs this repository cancels — `段階`, `記録`, `一覧`, `検査`, `比率`, `層`, `経路`, `事例`, `実体` — meet them, each cancelled because the field gives the word a different sense. None of them is a defect in the table.

## D-56 SKILL.md moves the marking of sentence relations, and the human level differs by genre

### Context

The density of markers that signal a sentence's intent differs sharply between human and AI writing. Among sentences after the first in a paragraph, 16.1% carry a marker across 35,626 sentences of professional Japanese translation, against 1.3% across 4,867 sentences of AI writing. T31 holds the measurement.

The layers differ in effect. A first draft written with `brief` sits at 0.9% and does not move. A first draft written with `skills/ja-style/SKILL.md` reaches 8.5%. Against the question D-53 left open — whether the same content works in the optional layer or only in the recommended one — the SKILL.md side moves it.

The current SKILL.md names only two markers, in one line: state a reason with `〜ためである` and introduce an example with `具体的には`, `たとえば` or `具体例として`. Those two are the only ones at human level. Across the nine Japanese documents of this repository, `ためである` appears 3.87 times per 100 sentences against 0.00 in the professional corpus, and `具体的には` 0.14 against 0.03. The markers it does not name sit at zero: `例えば` 0.00 against 1.75, `つまり` 0.00 against 0.47.

`superpowers:writing-skills` asks that the form of the guidance match the form of the failure. Prohibitions plus a rationalization table work when a rule gets broken under pressure; when the output has the wrong shape, stating what the output IS works, and a prohibition backfires. This case is the second kind.

### Decision

A table of relations and markers goes into `skills/ja-style/SKILL.md`, covering condition, purpose, means, reason, consequence, contrast, comparison, example and restatement.

The table is the list of words to choose from. It says so, and says it is not a reason to mark more places.

A condition limits where markers go: reread the sentence without one, and mark only where the relation to the previous sentence is not determined.

A step asks the user when a paragraph's intent is undecided. The granularity is the paragraph; no step asks about intent sentence by sentence.

The median sentence length target of 45 characters goes away.

### Rationale

Three wordings were compared across the same 15 specifications.

| Wording | Sentences holding it back | Marked, after the first | Per-document median |
|---|---|---|---|
| Current: names a reason and an example marker | — | 8.5% | 10.0% |
| Table, asking for a marker only where the relation is undetermined | 4 | 10.5% | 0.0% |
| The same wording with the frequency note restored | 3 | 19.5% | 14.3% |
| Table, asking to skip markers where the relation already reads | 2 | 24.8% | 22.2% |
| Table, asking that relations be marked after the first sentence | 1 | 36.8% | — |
| Professional Japanese translation | — | 16.1% | 11.1% |
| Japanese how-to documents written natively | — | 8.5% | 0.0% |

The wording sets the amount, exactly as D-53 found for the 中止法, and the count of sentences holding the rule back maps monotonically onto the output.

The four-sentence wording ships, because the human level depends on the genre. Professional translation marks 16.1% of later sentences and native Japanese how-to documents mark 8.5%, with per-document medians of 11.1% and 0.0%. All 15 specifications used for the measurement are how-to or reference documents, which puts them near the native side. The 10.5% of the four-sentence wording sits between the two genres, while 19.5% and 24.8% exceed both.

Dropping the length target follows from its being ignored under all three wordings: median sentence length came out at 27, 25 and 25 characters against the stated 45, while humans write 41 in translation and 35 natively. D-53 records that numeric targets are not obeyed.

Asking for subordinate clauses in a single sentence had no effect. With that instruction the 90th percentile of sentence length was 38 characters; without it, 36. Humans sit at 75 and 65. The instruction came out again.

### Consequences

Vocabulary was settled by measurement too. `標識`, the word first used for these markers, occurs zero times across the 798 reference documents, while `関係を示す` occurs four times. A word absent from the corpus is a word the field does not write, so the Japanese text now says `関係を示す語`. The procedure is in `docs/content/ja/writing.md`.

The 16.1% of professional translation is not reached, though the 8.5% of native how-to writing is exceeded. Which one is the target is a per-doctype decision, and per-doctype targets belong to the false-positive reduction design.

Per-relation differences were measured. Under the adopted wording, `場合` for a condition reaches 9.58 per 100 sentences, above the 8.00 of native how-to writing, where AI writing sat at 3.90. `そのため` reaches 2.99 against the human 0.41 and `一方` 1.80 against 0.15. The purpose marker `ために` stays at 0.60 against the human 4.14 and 2.41. With 167 sentences per condition, 0.60 is a single occurrence, so differences among the small values are noise. T31 holds the table.

The purpose marker falls short for the same reason sentence length does not move: without subordinate clauses there is nowhere to put `ために` or `によって`, and no wording changed that.

The output of `suikou plot` gained a `Paragraphs and intent` field: each section lists its paragraphs with an intent, and a paragraph whose intent cannot be settled goes to the user as a question. `writing_rules` is shared with `brief` and stays untouched, because anything added to `brief` moves the structural metrics (D-54).

`suikou hook post-tool-use` arrived with it. Registered on `PostToolUse`, it returns the positions of multi-sentence paragraphs right after a Markdown write. It passes no judgement: a shortfall of relation words cannot trigger a rule, so the hook states no verdict and only prompts the check on intent. It narrows to what was written, locating the `new_string` of an `Edit` or the `content` of a `Write` inside the file and naming only those lines; when it cannot locate them it prints nothing. `suikou hook config` prints the settings JSON.

Sentence length moved under none of the three wordings. The inability to build a long sentence is a separate problem from marker density: without subordinate clauses, the markers for condition, purpose and means can only sit across a sentence boundary.

## D-57 Failed co-occurrence cannot be detected from a frequency floor

### Context

Choosing words one at a time still leaves pairs of noun and verb that do not hold. In `規範を置く` neither `規範` nor `置く` is wrong on its own, yet the pair does not work, and a word-level substitution table cannot see it. T19 holds the background and the review of prior work.

T19 left open the possibility of extracting unnatural candidates from a floor on co-occurrence frequency, with the decision deferred to measurement.

### Decision

Nothing is built to detect failed co-occurrence.

Nor is a replacement verb drawn from the reference corpus.

Manual registration in the glossary stays, with `を作る→を作成する` as the one entry of that shape.

### Rationale

With the 693 documents of `corpus/cache/pro_ja` as the reference, the ⟨noun, を, verb⟩ triples give 4,584 distinct pairs across 10,484 occurrences.

| Target | Documents | Pairs | Absent from the reference | Documents firing at a floor of one |
|---|---|---|---|---|
| Japanese how-to documents | 200 | 2290 | 63.9% | 85.5% |
| AI writing | 150 | 4258 | 83.6% | 96.7% |
| This repository | 9 | 743 | 80.3% | 88.9% |

Absence from the reference, used as a trigger, fires on 85.5% of human how-to documents. That is not a rule. The human-to-AI gap is 20 points at the pair level and 11 points at the document level.

Sparsity is the cause. With only 4,584 distinct pairs across 693 documents, most pairs appearing in another document are absent from the reference. A larger corpus does not settle it, because the distribution of pairs has a long tail and the floor has no position to sit at.

Suggesting the replacement fails as well. Restricted to light verbs, pairs absent from the reference number 125 in the how-to corpus and 268 in the AI corpus, of which only five and eight have the same noun paired with a Sino-Japanese verb somewhere in the reference — 4% and 3%. The reference cannot supply the replacement.

This lands on the same side as Nakano and Tomiura, who report that narrowing 32,822 verbs to roughly 600 is the limit and conclude that such a list is not usable as a suggestion for a writer. The measurement here hits the same wall with a smaller corpus.

### Consequences

The licence terms of the three language resources stay unchecked: the Kyoto University case frames, the NTT Japanese Lexicon, and BCCWJ. Case analysis requires dependency parsing, which exceeds what the `Morphology` trait is responsible for, so the terms would not change the design decision.

The measurement has a limit. Triples are taken from a three-token window, so a pair with a word between its parts is missed and the reference holds fewer distinct pairs than it should. Taking them correctly requires dependency parsing.

`examples/colloc_floor.rs` stays, so the same judgement can be repeated against another corpus.

## D-58 Figures come from a generator, and their density sits above the measurement

### Context

The design chapter carried no figure at all. Writing the figures into a separate document was a mistake: figures belong in the chapter that argues the point, and two documents on one subject leave the reader unsure which to read. The separate explanation was merged into the design chapter.

Before that merge the figures did not reach the reader at all. Two causes stood behind that.

The first generation emitted broken SVG. Escaping was insufficient where the mxfile goes into the `content` attribute, leaving raw quotes inside an attribute value. Regenerating fixed the files, but a figure loaded through `<img>` lets the browser keep the broken version in its cache.

The figures themselves were weak. Boxes carried names and the arrows carried no words. The `diagrams` guidance of Claude's artifacts server rejects that shape by name, calling it a restated option list.

### Decision

Figures live as `.drawio.svg`, emitted by a generator that writes the SVG and the mxfile together. `research/figures/make_primer_figures.py` is that generator.

Figures go inline in the body. An SVG loaded through `<img>` does not inherit `currentColor` and cannot follow a light or dark theme, and inlining also removes the relative-path and cache failure modes. A Hugo shortcode performs the expansion, reading from `static/figures/`.

A figure sits in the chapter that covers its subject. No document collects figures on its own.

The generator numbers the figures in order of appearance; a human numbering them breaks when sections move.

Arrows carry words. Diagrams depict the mechanism rather than the name. A figure holds three to six boxes.

Density sits above the measurement: for design, overview and explanatory doctypes, one figure per major section, around 1.5 per thousand characters.

Hugo or Zensical is the default for documents.

`skills/figures/SKILL.md` holds the rules together with the sources.

References go at the end of the document or of the chapter.

### Rationale

The share of human technical documents carrying a figure was measured, excluding code blocks.

| Corpus | Documents | With a figure | Median per 1000 characters |
|---|---|---|---|
| Japanese how-to documents | 200 | 26% | 0.75 |
| Vue, Japanese translation | 52 | 25% | 0.20 |
| React, Japanese translation | 52 | 23% | 0.34 |
| Kubernetes, Japanese translation | 284 | 9% | 0.18 |
| Rust Book, Japanese translation | 94 | 9% | 0.26 |
| MDN, Japanese translation | 300 | 4% | 0.35 |

None of the nine Japanese documents in this repository carries a figure.

That measurement does not set the ceiling. The decision is the owner's, for two reasons.

The sample is skewed. It holds API documentation and introductory books, with no design documents and no decision records, so the doctype where figures help most is absent.

The absence reflects the cost of drawing. Long-standing documentation was written before a text format such as SVG was common, when drawing a figure by hand was expensive, so leaving figures out was a consequence of cost rather than evidence that readers did not want them.

Holding a figure to three to six boxes follows IDEF0, which sets that range per diagram and whose implementations warn outside it. A strip of elements of one kind counts as one.

The 4.5:1 contrast ratio between lines, text and background follows the AWS networking guidance.

Limiting the diagram types to four follows the finding that the UML types used in practice are few.

A figure goes immediately after the text first refers to it, numbered in order of appearance, with the explanation in the caption. Engineering writing guides agree on that shape.

Source types stay distinguished. The artifacts guidance is first-hand. IDEF0, AWS and the university guides are second-hand summaries from search, and their full text is unverified.

### Consequences

The design chapter now carries ten figures. A section on the Japanese-language background opens it, explaining word origin, the conjunctive form, noun-phrase headings and demonstratives with worked examples, so the chapter asks no linguistics of its reader.

The site stylesheet holds the figure styling, so no chapter carries a look of its own. Text and strokes inherit `currentColor` and read on a light or a dark ground alike.

Two false positives turned up and were cancelled in the allow list. `語種` draws `register/rare-wago` because the dictionary returns `語り草` as its lexeme. `矢印`, `箱` and `言葉` draw the same rule because the reference corpus is API documentation, where the vocabulary of diagrams is thin.

Explanatory sentences no longer sit inside the drawing. The earlier figures carried notes inside the SVG; those moved to the caption.

## D-59 The review harness targets Zensical first

### Context

The review harness lets a reader open a built document in a browser and attach comments to it. Its input is a directory of built output, so no generator is assumed.

D-49 keeps this documentation site on Hugo, because the site ships two languages from one build and Zensical cannot do that. Read on its own, that decision would also fix the verification target as Hugo.

### Decision

The review harness targets Zensical first. Its test material is output from Zensical 0.1.4. Hugo is covered by this repository's own documentation.

The site itself stays on Hugo. D-49 stands.

### Rationale

D-49 chose a generator for one site. The range a tool can handle is a separate question, and one repository's constraint is no reason to narrow it.

Zensical's output was measured before the design settled. `docs/design.md` lands at `site/design/index.html`. Pages link to each other relatively, so the links resolve wherever the tree is served from. `sitemap.xml` carries absolute URLs derived from `site_url`, which gives the path prefix. The body sits inside `article.md-content__inner`.

Hugo's output differs. It writes the `baseURL` path into every link, so serving the tree anywhere else yields 404 for links and stylesheets. Handling both shapes is what makes the generator-agnostic claim stand.

### Consequences

Prefix detection reads `sitemap.xml` first, since both generators emit it, and falls back to `<link rel="canonical">`.

The script looks for the body container starting from `article.md-content__inner`.

## D-60 The site moves to Zensical, with the cover page as the entry to each language

### Context

D-49 kept the site on Hugo because Zensical cannot ship two languages from one build. That decision read the generator's feature list and never asked whether the documents could be arranged differently.

### Decision

The site moves to Zensical. This supersedes D-49.

Each language gets a directory, `content/ja/` and `content/en/`, and the cover page `content/index.md` is the entry to both. The cover carries nothing but the two links. The table of contents splits by language, with Japanese first.

### Rationale

What Zensical lacks is a canonical language that varies per page. Shipping several directories from one build is something it already does. Once the language choice lives on the cover page, the only missing piece is a per-page language switcher.

The arrangement was measured. `content/ja/design.md` lands at `site/ja/design/index.html`, and `content/en/design.md` at `site/en/design/index.html`. The table of contents splits into a section per language. Search puts both languages in one index.

Figure inclusion works too. The `--8<--` syntax of `pymdownx.snippets` expands an SVG from `docs/figures/` into the body, and a CSS `counter` numbers the figures in order of appearance. That reproduces what the Hugo shortcode did, without tying the documents to one generator.

### Consequences

English pages also carry `lang="ja"`. The canonical language is a project-wide setting. Screen readers and hyphenation treat English pages as Japanese. Japanese is the primary language here, so the cost is accepted.

English URLs change. Hugo made English the default language and served it at `/design/`. Zensical serves it at `/en/design/`.

CSS emits the figure caption prefix, so English pages mark their figures with `<figure class="en">`. CSS cannot read the language of the page.

D-18 kept external themes out. That rule does not apply under Zensical, whose theme ships with the generator and cannot be separated from it.

## D-61 Source reachability belongs in the pre-generation instructions, not in a check rule

### Context

A rule was added to the writing conventions: every source that has a URL carries a link to it, because a list the reader cannot follow to the original does not establish anything. Once the convention exists, whether `check` should enforce it has to be decided.

The candidate rule reads: inside a section that lists sources, flag any list item that carries neither a link nor a year.

### Decision

It does not become a `check` rule. It goes into `brief` as a pre-generation instruction. A `notice` doctype is added so that the sections a third-party notice needs are given as a frame.

### Rationale

It fires on human writing. Of the 4,016 documents in the reference corpora, 353 carry a section of sources, and the candidate rule fires on 144 of them (40.8%).

Reading what fired showed that most of it was not a source at all. MDN's `{{domxref(...)}}` becomes a link once rendered. The `src/...` paths listed in architecture decision records point at code, not at sources.

The measurement was repeated under tighter conditions: only sections named 参考文献, 引用文献, 出典, References, Bibliography or Citations, with "See also" excluded; MDN macros counted as a means of reaching the source; and items whose body is nothing but inline code left out. Even so, 18 of the 56 documents with such a section still fire (32.1%), and 96 of 269 items (35.7%).

What remains is not carelessness. Items that name a thing and nothing more, such as `Natvis` and `Pretty Printers`, occur in human documents. A rule that flags one document in three contradicts the rule in `CLAUDE.md` that a candidate firing on human writing is excluded.

As an instruction handed over before generation, however, it costs nothing. Ignoring it produces no false finding. It belongs in the optional layer of the three-layer arrangement.

### Consequences

The requirement is in `brief` at the balanced and detailed levels. The detailed level also covers notices for material taken from others, because the ISC and MIT licenses make carrying the license text in every copy a condition: the basis is the license, not a style guide.

The `notice` doctype was added, with sections for the license, the third-party material and what is not included. The third exists to place material used only for measurement and never redistributed. Mixing it with what ships leaves the reader unable to tell what the notices apply to.

The candidate is recorded in `[rejected]` in `corpus/baselines.toml`, so the measurement does not have to be repeated when it is proposed again.

## D-62 Sentence linkage and visible reasoning go into the instructions, for explanatory types only

### Context

The owner said the prose "lacked an organic feel" and named two properties: that the logical relation and order between sentences is shown, and that the writer's line of thought is visible in the text.

Four frameworks address the same properties. Gopen and Swan observed that when old information is not placed at the head of a sentence a logical gap opens, and the reader has to assemble the relation unaided. Centering Theory and the entity grid measure local coherence by whether adjacent sentences keep their focus on the same entity. Hyland's metadiscourse classifies the words through which a writer's judgement surfaces. On the Japanese side the norms are Ishiguro's four classes and ten types of connective, and Kinoshita's *Rikakei no Sakubun Gijutsu* (Chuko Shinsho, 1981).

### Decision

No `check` rule is added. The guidance goes into three layers: `brief`, `skills/ja-style/SKILL.md`, and hooks. It applies only to document types that explain a line of reasoning. An `explains_reasoning` flag was added to the type definitions and given to design, decision, overview, and enhancement.

### Rationale

The sharpest difference is in examples. Among relation words, the share that introduces an example is 8.5% in human decision records, 15.1% in procedures, and 19.6% in translation. It is 0.0% in AI documents and 0.8% in this repository's documents.

Restatement points the same way. Its density per thousand characters is 0.06 to 0.11 for human writing, 0.00 for AI, and 0.02 for this repository.

The distribution of words is skewed as well. Per thousand sentences, this repository's documents use `そのため` 12.6 times, three times the 4.1 of human procedures, while `例えば` appears 0.6 times, one twenty-third of the human 13.7. `つまり`, `この場合`, `まず`, and `次に` do not appear at all. The total is sufficient; only the distribution is off.

The firing rate is what rules this out as a rule. Among documents with at least 1000 characters of prose, the share with no example at all is 84.0% for human decision records, 60.0% for procedures, and 25.7% for translation. The share with no restatement is higher still.

Linking through old information is not adopted. Human translation scores highest at 7.4% to 8.0%, and decision records written natively in Japanese score lowest at 2.7%. Omitting the topic is natural in Japanese, so a high linking rate may be a sign of translationese.

Restricting by type also rests on measurement. The density of words showing the writer's reasoning is 0.44 in human decision records and 0.29 in procedures: the more a document recounts how a judgement was reached, the more the judgement surfaces. A procedure is expected to keep a fixed form, where examples and restatements interrupt the steps.

### Consequences

`brief` prints a section on showing the line of reasoning for the explanatory types only. For documents of those types, hooks prompt a check, paragraph by paragraph, for places where an example or a restatement could be added. They make no verdict.

The shortage of examples and the old-information link were recorded under `[rejected]` in `corpus/baselines.toml`.

## D-63 Comma usage divides by document type, and no condensing effect was found

### Context

The owner raised two points. One confirmed that the purpose of relation words is readability and condensation. The other asked whether commas are used differently by people and by AI, as opposed to comparing how many there are.

### Decision

No comma rule is added. The difference in usage is written into `skills/ja-style/SKILL.md` as guidance.

The condensing effect is removed from the guidance, which now says that what relation words provide is a relation the reader can see.

### Rationale

Comma usage can be measured. Classified by the part of speech of the word before the comma, the distribution divides by document type.

| Before the comma | Human translation | Human procedures | Human decision records | AI | suikou itself |
|---|---|---|---|---|---|
| Topic (は, も) | 30.3% | 26.8% | 11.0% | 18.5% | 19.2% |
| Renyo form | 10.6% | 14.5% | 22.3% | 23.4% | 22.6% |
| Te-form | 5.0% | 4.1% | 2.2% | 1.9% | 2.3% |
| Conjunction | 3.0% | 2.1% | 1.8% | 0.6% | 2.2% |
| Adverb | 3.1% | 1.4% | 0.5% | 0.2% | 0.2% |

The lean toward the renyo form cannot serve as a discriminator. AI stands at 23.4%, but human decision records written natively in Japanese stand at 22.3%. The difference comes from the document type, not from the writer.

What does divide by writer is the comma after a sentence-initial conjunction or adverb: 0.5% to 3.4% for human writing against 0.6% and 0.2% for AI. This, however, is the shortage of relation words showing up on the punctuation side, the same phenomenon as D-56 seen from another angle, and gives no ground for a separate rule.

The condensing hypothesis is supported by none of three measurements. Splitting 596 human documents in two by how many relation words they use gives the following.

| Quantity measured | Few relation words (7.1%) | Many relation words (20.0%) |
|---|---|---|
| Median sentence length | 49.0 characters | 49.5 characters |
| Sentences per paragraph | 1.96 | 1.97 |
| Reuse of a word from the previous sentence | 12.8% | 13.2% |

Nor is there a relation between the share of commas that follow a renyo form and sentence length: 29.6 words on the low side and 28.9 on the high side.

### Consequences

A section on commas was added to `skills/ja-style/SKILL.md`, showing the comma after the topic and after a sentence-initial conjunction.

No statement that relation words shorten prose is made, because adding them for brevity produces no measurable effect. The record exists so that the mistake of D-27 is not repeated with a different metric.

The comma-usage ratios were recorded under `[rejected]` in `corpus/baselines.toml`.

## D-64 AI sentences are short and undeveloped, and the wordiness to condense is in this repository's own documents

### Context

D-63 showed that comma density is the same while usage differs. The owner suggested that something must be standing in for something else, and asked for ways to avoid wordiness and condense prose drawn from general writing guidelines.

### Decision

No rule on sentence construction is added. A condensing procedure goes into `skills/ja-style/SKILL.md` and `brief`, with the target forms narrowed by measurement.

### Rationale

What changes is not the kind of structure but the length of a sentence. Counted by morpheme, AI has 4.07 topics per hundred words, more than any human group. Subordinate clauses stand at 2.37 and adnominal modifiers at 1.29, both overlapping the low end of the human range.

| | Words per sentence | Topics per 100 words | Subordinate clauses per 100 words | Adnominal modifiers per 100 words |
|---|---|---|---|---|
| Human translation | 35.0 | 3.14 | 3.26 | 2.29 |
| Human procedures | 27.7 | 3.14 | 3.03 | 1.70 |
| Human decision records | 29.6 | 3.34 | 2.64 | 1.28 |
| AI | 24.1 | 4.07 | 2.37 | 1.29 |

AI sets up a topic and closes the sentence at once. A person sets up a topic, develops it with subordinate clauses and adnominal modifiers, and places commas there. The difference in comma usage is this difference showing up in punctuation. It also agrees with the finding of D-54 that sentence length does not move under instruction.

Candidates for wordiness were taken from the hidden verbs of plainlanguage.gov: turning a verb into a noun calls for a light verb to hold it up. In Japanese this is the relation between `検査を行う` and `検査する`.

| Candidate (per 10,000 characters) | Human procedures | AI | This repository |
|---|---|---|---|
| Light verb (を行う) | 1.47 | 0.34 | 2.06 |
| という | 3.74 | 1.78 | 7.13 |
| に関する, に対する | 2.12 | 0.29 | 4.41 |
| において, における | 1.39 | 0.24 | 3.38 |

AI uses fewer of every candidate than people do. The premise that AI prose is wordy does not hold for these forms; it is the other face of short sentences.

The documents with the excess are this repository's: 1.4 times the human rate for light verbs, 1.9 times for `という`, 2.1 times for `に関する`, and 2.4 times for `において`.

### Consequences

No rule is added. The forms occur often enough in human documents that any threshold would fire on them.

The guidance separates condensing from compressing. Condensing removes the words that only prop a sentence up; compressing packs meaning into a single word. The latter breeds coined terms and is not adopted.

Mechanical replacement is ruled out. Changing `実験において観測された` to `実験で観測された` brings the sense of place forward, so each case is read and judged on its own.

## D-65 Topic shift is adopted as a metric

### Context

D-64 showed that AI sentences carry more topics per word and are short. The owner suggested that the number of topics might bear on the flow of thought. The question examined was not the number of topics but what the topics refer to.

### Decision

`ja.topic_shift_ratio` is adopted: among the second and later sentences of a paragraph, the share that state a topic whose word does not appear in the previous sentence. The threshold is 0.40 and the severity is warning.

### Rationale

Centering Theory holds that in coherent text adjacent sentences keep their focus on the same entity. In Japanese the binding particle marks the topic, and a continuing topic is omitted. A sentence that states a topic without a link to the previous sentence was counted as an abrupt change of focus.

Measured per document, the ratio separates human and AI writing.

| | Median |
|---|---|
| Human translation | 21.9% |
| Human procedures | 20.8% |
| Human translation (Kubernetes) | 23.8% |
| Human decision records | 25.7% |
| AI | 31.1% |

The firing rates by threshold are as follows.

| Threshold | 590 human documents | 56 AI documents |
|---|---|---|
| 0.30 | 18.8% | 53.6% |
| 0.35 | 8.0% | 44.6% |
| 0.40 | 4.2% | 35.7% |

0.40 is adopted. Firing on human documents stays at 4.2%, lower than any metric already in use; `ja.prose_ratio` fires on 29.0% of human documents.

The metric is independent of demonstrative density. Dividing the 590 human documents into three by demonstrative density leaves the share of abrupt shifts unchanged at 28.6%, 30.5%, and 29.3%. `ja.demonstrative_per_1k` does not capture this property.

### How the false positives were removed

The first implementation mistook the end of a conditional clause for a topic. Counting `場合` in `判断した場合は戻る` as a topic turns every sentence with a conditional clause into a shift. Formal nouns were excluded from topics.

Words that point back were misread too. `この検証は` and `前者は` point back by definition, and they are now counted as linked.

A further error extracted a suffix alone, taking `さ` from `適切さは`. A topic is dropped only when it consists of a single one-character element.

Across these fixes the gap between AI and human writing narrowed from 1.24 times to 1.16 times. The false positives had been inflating the difference.

### Consequences

The metric is computed only in a build that includes the dictionary, and not for a document with fewer than 20 second-or-later sentences.

Every document in this repository falls below the threshold. Their median is 34.9%, higher than human writing but short of firing.

## D-66 The renyo guidance now asks for the relation to be restored after a split

### Context

After the official documents were rewritten under the guidance of D-62 to D-65, the owner said that the design chapter had got worse and asked that reducing the amount of text not be made a goal.

Measuring before and after the rewrite confirmed it.

| Document | Mean sentence length, before | After | Sentences of 20 characters or fewer, before | After |
|---|---|---|---|---|
| Design | 41.1 | 32.1 | 11.8% | 21.5% |
| Writing | 42.5 | 30.3 | 6.0% | 25.1% |
| Tuning | 40.6 | 31.1 | 5.6% | 15.3% |

There were two causes. One was that the guidance for `ja.renyo_per_1k` read "reduce renyo joins and split the sentence", asking for the split alone. Splitting at the full stop on that instruction removes the order and causation the original sentence carried and leaves a run of short sentences. As D-64 showed, short sentences are a mark of AI writing, and the median in human documents is about 49 characters. The other cause was that, while fixing outdated passages, whole sections such as the implementation plan and the settled decisions were deleted without checking their content.

### Decision

The guidance for `ja.renyo_per_1k` is changed to "reduce renyo joins; where a sentence is split, restore the relation between the sentences with a subordinate clause or a relation word".

A section on avoiding over-splitting is added to `skills/ja-style/SKILL.md` and a section on rewriting to `skills/suikou/SKILL.md`, giving the step of comparing the amount of prose and the mean sentence length before and after a rewrite.

A lower bound on sentence length does not become a metric. The share of short sentences moves widely with document type, so it cannot become a rule until its firing rate on human documents has been measured.

### Consequences

The official documents were returned to the text that preceded the rewrite, and only the outdated passages were corrected and the content of D-62 to D-65 added. After that, the mean sentence length is 43.3 characters for Design, 40.5 for Writing, and 41.8 for Tuning, and the share of sentences of 20 characters or fewer is back at its earlier level.

## D-67 The linkage findings hold for English in direction, and go into the instructions rather than a rule

### Context

The measurements of D-62 to D-65 covered Japanese documents. The owner pointed out that much of what was learned in Japanese, connectives above all, should apply to English as well, and asked for whatever research was needed to be done and reflected. The English `brief` had been printing the Japanese figures (examples at 8.5% to 19.6%, AI at 0.0%) as its own.

### Decision

The same properties are measured on the English corpora, and the figures in the English `brief` are replaced with English measurements. Opening later sentences with a relation word or a word that points back, and not cutting sentences short, are added to the guidance for the explanatory doctypes.

No `check` rule is added.

### Rationale

The measurement uses `research/coherence/measure_en.py`. It approximates by the spelling of sentence openings without part-of-speech analysis, and it drops any document in which function words are under a fifth of the words as not being English.

| Measure | Reference | Rust RFCs | KEPs | ADRs | READMEs | AI |
|---|---|---|---|---|---|---|
| Sentences opening with a relation word | 22.2% | 22.6% | 17.6% | 9.5% | 9.1% | 3.9% |
| Sentences opening with a relation word or a word that points back | 38.2% | 46.5% | 40.3% | 29.5% | 18.6% | 13.4% |
| Examples per thousand words (mean) | 4.10 | 2.71 | 1.17 | 1.64 | 1.43 | 0.70 |
| Documents with no example | 8.3% | 7.7% | 31.2% | 54.5% | 35.4% | 58.1% |
| Sentences of eight words or fewer | 9.4% | 8.3% | 9.4% | 9.5% | 16.9% | 17.1% |

The ratios are per-document medians over the second and later sentences of each paragraph. On every row AI documents sit on the low side of human documents, and on the high side for short sentences. The direction matches the Japanese results.

Wordy forms behave as they did in Japanese. `in order to` and `there is` are rarer in AI documents, so the premise that AI prose is wordy fails in English too. Subordinator density is 0.72 to 1.60 for human writing against 0.87 for AI; the ranges overlap and it is not used as evidence.

READMEs are what rules out a rule. A threshold of 0.06 on the share of sentences opening with a relation word or a word that points back fires on no reference document, RFC, KEP, or ADR, but it fires on 3.7% of human READMEs and on only 5.3% of AI documents. Raising it to 0.10 brings AI to 23.7% and READMEs to 18.5%. READMEs written by people line up fragments, which puts them close to AI documents.

The AI sample is also thin: 62 documents once non-English ones are removed, and 38 with at least 20 later sentences.

### Consequences

The English `brief` shows English measurements for the explanatory doctypes, and not for READMEs or procedures.

A table of the measurements was added to the English Writing chapter. The English sentence-opening linkage was recorded under `[rejected]` in `corpus/baselines.toml`. Collecting English AI documents again with the document types matched would justify another look.

## D-68 A document type for skills is added, and the README opens with an overview and hands detail to the docs

### Context

Having read the README and the `SKILL.md` files on the review screen, the owner raised three points. No document type corresponds to `SKILL.md`, and those files, which are meant to give instructions, recount history. The README carries fine-grained installation steps and does not follow the usual shape of moving from an overview to detail. And the Japanese term for document type suggests static types in a programming language.

### Decision

A `skill` document type is added. Its norms are taken from Anthropic's [Skill authoring best practices](https://platform.claude.com/docs/en/agents-and-tools/agent-skills/best-practices). No section is required, and the norms are passed through the output of `brief`. The type does not carry `work_notes_ok`, so `structure/work-note` reports history.

History and the course of measurements are removed from the three `SKILL.md` files. The evidence behind the `ja-style` conventions moves to `evidence.md`, and the body gives only the path. Later the owner pointed out that the evidence is too short for a separate file to help, and it was merged into the last section of `SKILL.md`.

The README is ordered as definition, screenshot, highlights, a one-line install, and usage, and each section hands its detail to the documentation site. The fine-grained installation steps move to an Install page added to the site.

The Japanese term is unified as ドキュメントタイプ. It is registered in `.suikou/defined.toml`, and `glossary/defined-name` reports the earlier wording.

### Rationale

The skill guide derives its norms from the nature of the reader, not from style. The body consumes the agent's context, so it holds only what the agent does not already have. Time-sensitive information stays out of the body. Steps are stated explicitly and in order. The body stays under 500 lines, with detail moved to files one level away. A recounting of history runs against every one of these.

The guide prescribes no section layout. Section presence is therefore not checked, and the three sections its examples use, workflow, examples, and reference, are carried as optional.

The prose ratio, the list ratio, and the densities of demonstratives and formal nouns are not applied to skills. Their thresholds were calibrated on prose-centred corpora and do not hold for a document made mostly of numbered steps. No corpus of skills has been measured, so no number is chosen and the metrics are simply not applied.

The shape of the README was settled by looking at the READMEs of 17 widely used tool repositories. All 17 put an image near the top, and the install or getting-started section is among the first two sections in most of them. The short ones (364 words for claude-code, 446 for codex, 1068 for uv) show a brief example in each section and then hand over to the matching page of their documentation; uv closes each section in the form `See the installation documentation`.

### Consequences

`suikou doctype` gains an option for a document that an agent reads as instructions. Skills are assigned under `skills/` through `[paths]` in `.suikou/structure.toml`.

An Install page was added in Japanese and English. The status section of the README was removed, as it was the author's own notes.

Where the tool's Japanese output refers to the document type, the wording changes.

## D-69 The English decision log takes the same vocabulary threshold as the decision document type

### Context

The English decision log measured 0.733 on `en.mattr100`, above the default threshold of 0.71. The warning had been present since v0.4.0 (0.741), but the check in use counted only findings that carry a position and did not see it.

On the other English pages the cause was that one thing was called by several words, and the warning went away once one word was used for one thing. The decision log is about 32,000 words, and its value does not fall unless every record from D-1 on is translated again.

### Decision

In `.suikou/profile.toml` of this repository, the `en.mattr100` threshold of the `log` document type is set to 0.88. The text of the log is not rewritten. The `log` document type of the built-in profile is not changed.

### Rationale

The document type of this file is `log`, but its content is a series of decision records, each with a context, a decision, a rationale, and consequences. On 190 ADRs written by people, the default threshold fired on 45% (D-43). Each decision record deals with a different thing, so fewer words repeat. From that measurement the built-in `decision` document type already has its threshold at 0.88.

`en.mattr100` is the mean over windows of 100 words. For that reason, putting the records into one file leaves the value almost the same as measuring each record alone. In other words, this warning comes from the nature of the document type and not from varied vocabulary.

Translating the old records again to lower the metric was rejected. It would change the wording of every record, and it goes against the principle that a metric is not minimized for its own sake.

The built-in `log` document type is left alone because no corpus of logs has been measured. There is no evidence that the same value holds for task lists or change histories.

### Consequences

In this repository the vocabulary metric loses detection power on English documents of the `log` document type. The only such document is the English decision log. The Japanese thresholds are unchanged.

## D-70 Finished tasks are removed from the task list, and the demonstrative metric gets a lower limit on body length

### Context

`TASKS.md` held the records of T1 through T48 in more than 1,700 lines, and most of them were the history of finished tasks. That history repeats the decision log. The unfinished items were scattered inside the sections of finished tasks, so the remaining work could not be read as one list. `TASKS.md` itself also carried four warnings from the document metrics.

### Decision

The finished tasks are deleted from `TASKS.md`, and only the unfinished work is listed, numbered from T49. An unfinished item that can be checked on the spot is checked and closed.

`ja.demonstrative_per_1k` gets a lower limit of 1,000 body characters. For a document with a shorter body, this metric is not judged.

### Rationale

The following items were checked and closed.

- **Reproducing the thresholds with `suikou baseline`.** Run where the corpora are present, the Rust RFCs gave 0.761 for `en.mattr100` and 0.544 for `en.prose_ratio`, which match the 0.76 and 0.54 of the `design` document type. The ADRs gave 0.878 for `en.mattr100`, which matches the 0.88 of the `decision` document type. The reference corpora gave 0.795 for `en.mattr100` and 0.674 for `ja.mattr100`. These are larger than the defaults of 0.71 and 0.60 because a default threshold is placed between the human range and the AI range, not at the outlier fence.
- **The sentence count of an unescaped document.** A test now compares it with `unescape.json`, the expected values of the reference implementation. The sentence count of the unescaped document matches the expected 11.
- **Distribution.** The releases up to v0.5.2 confirmed the path from pushing a tag to publishing the release.
- **How `brief` is called.** The skill does not embed the output of `brief`; it runs `brief` each time as a step.
- **A kango ratio for each paragraph.** The advice it would have pointed to, not to stack kango nouns, was not supported in D-54. For that reason it is not added.
- **Replacing `食い違う`.** The word does not appear once in the reference corpus, and it was replaced with `一致しない` and `不一致`. It was also deleted from the list of allowed words.
- **Findings that had been missed.** Every document metric warning on the English pages was resolved by D-69.

The demonstrative metric lacks resolution on a short document. In a document of 1,000 characters, one demonstrative more or less moves the value by 1.0. The threshold is 4.5. Even on a corpus of explanations written by people (the 798 documents of `corpus/cache/pro_ja`), the shorter the body, the more often the metric fires.

| Body characters | Documents | Firing rate |
|---|---|---|
| 0 to 499 | 237 | 70.0% |
| 500 to 999 | 91 | 51.6% |
| 1,000 to 1,999 | 140 | 47.1% |
| 2,000 to 3,999 | 160 | 34.4% |
| 4,000 or more | 170 | 20.0% |

The lower limit is 1,000 characters because below it the metric fires on more than half of the human documents. In other words, below that limit the metric measures one word more or less and not the nature of the document. The measurement can be repeated with `research/shortdoc/demonstrative_by_length.py`.

### Consequences

A Japanese document with a body shorter than 1,000 characters no longer gets the demonstrative finding. In this repository the Japanese overview page is such a document.

Even with the lower limit, the firing rate above 1,000 characters is 20.0% to 47.1%, which is higher than expected. On the corpus of how-to guides the metric fires on 56.9% to 77.8% regardless of length. The lower limit resolves neither, and both remain as T49. Whether the formal noun metric needs the same lower limit has not been measured, and it remains as T50.

## D-71 A corpus of Japanese original writing is added, and the density thresholds are set again from the distribution of each document

### Context

Most of the work left in D-70 was blocked because no corpus existed. The Japanese reference corpus (`corpus/cache/pro_ja`) consisted only of translations and held no document written in Japanese from the start. The Japanese documents collected from GitHub could not be shown to be free of AI writing, so D-44 had ruled them out for calibration.

The measurement in D-70 had also shown that the demonstrative metric fires on 20.0% to 47.1% of documents written by people.

### Decision

The commit date is the means of confirming that a person wrote a document. The cutoff is 2022-11-30, the day ChatGPT was released, and only the content at a commit before that date is fetched. Two kinds of corpus were added on this basis.

| Corpus | How it is fetched | Documents |
|---|---|---|
| Japanese original writing | 13 known repositories such as training material and textbooks | 223 |
| Japanese design documents | Code search candidates that have a commit before the cutoff | 27 |
| How-to guides with defined sections | Same as above | 39 Japanese, 103 English |
| Overviews | Same as above | 113 Japanese, 250 English |

With these corpora the following was decided.

- The threshold of `ja.demonstrative_per_1k` changes from 4.5 to 2.5.
- The threshold of `ja.keishiki_meishi_per_1k` changes from 8.5 to 5.0, and the metric gets the same lower limit of 1,000 body characters as the demonstrative metric.
- For the `design` document type, `ja.mattr100` is 0.64 and `ja.prose_ratio` is not applied.
- `structure/work-note` reports the Japanese `未実装` and `未対応` as the state of the work. It also skips any span inside quotation marks.
- `maint/item-count` also reports the English form with `key` or `main` in it, as in `three main approaches`.
- For `maint/time-dependent`, checking list items is the specified behavior.

The owner chose the new density thresholds after reading the measured values.

### Rationale

**The density thresholds.** The former thresholds came from values over whole corpora. Human writing measured 5.69 to 6.47 and AI output 1.38 to 3.39, and 4.5 lies between them. The value of each document, however, differs widely by source.

| Source | Documents | Median | Fires at 4.5 | Fires at 2.5 |
|---|---|---|---|---|
| Original writing | 200 | 5.53 | 37.5% | 13.5% |
| Translation (Kubernetes) | 153 | 4.94 | 38.6% | 12.4% |
| Translation (MDN) | 141 | 4.39 | 53.2% | 17.7% |
| Translation (React) | 48 | 8.47 | 10.4% | 2.1% |
| Translation (the Rust book) | 77 | 7.57 | 6.5% | 0.0% |
| Translation (Vue) | 49 | 5.56 | 26.5% | 2.0% |
| AI | 103 | 1.92 | 86.4% | 57.3% |

Over the 668 human documents together, the metric fires on 34.7% at 4.5 and on 10.9% at 2.5. In other words, the former threshold reported one human document in three. The formal noun metric was in the same state. At 8.5 it fires on 42.5% of the human documents and 94.2% of the AI documents, and at 5.0 on 14.5% and 71.8%.

The observation in D-70 that the metric fires often on how-to guides did not come from the document type. On the Kubernetes pages translated by people, the task pages and the concept pages fire at 40.7% and 37.4% at 4.5, which is almost no difference. The how-to corpus that fired often had been collected from GitHub, and the distribution of its values lies between the human one and the AI one.

**Design documents.** At the default thresholds, of the 27 design documents from before the cutoff, `ja.mattr100` fired on 48.1% and `ja.prose_ratio` on 66.7%. The calibrated value of `ja.mattr100` is 0.71, but at that value the metric fires on 3.3% of the AI documents and no detection power is left. For that reason the value is 0.64. It fires on 18.5% of the human design documents and on 36.0% of the AI documents. The quartiles of `ja.prose_ratio` spread from 0.32 to 0.93 and the calibrated limit falls outside the range of the metric, so it is not applied.

**Decision records.** Of 842 code search candidates for Japanese decision records, none had a commit before the cutoff. The Japanese `decision` document type could not be adjusted.

**The required section of an overview.** `structure/missing-section` was measured on overviews from outside this repository. It fires on 4.1% of 242 English documents and on 12.6% of 111 Japanese documents, so the required section holds for outside documents too. The candidates were found by the file names `overview.md` and `introduction.md` and by the phrases `とは` and `is a`, so they may lean toward documents that open with a definition.

**The order of sections in a how-to guide.** The how-to guides with two or more defined sections number 95 in English and 38 in Japanese. `structure/section-order` fires on one English document (1.0%) and on no Japanese document. Until D-70 only seven documents met the condition, and a result of zero could not serve as evidence.

**The forms of a work note.** A document that contains any of the four forms of `structure/work-note` makes up 9 of 150 Japanese AI documents (6.0%), 0.6% of the human explanations, and 2.7% of the original writing. The same forms hold in Japanese. `未実装` and `未対応` appear in 18 AI documents (12.0%), in 1 of 223 documents of original writing, and in none of 798 translations. The English `not implemented` and `for now` appear in 4.0% of the AI documents and in 2.5% to 18.5% of the human documents; they do not separate and are not added.

**Skipping quoted spans.** Words inside quotation marks explain a form or report what someone else said. With quoted spans skipped, the number of matching documents did not change on the four Japanese corpora and on three English corpora. On the Rust RFCs it went from 29 to 28, and the one that dropped was a quoted remark.

**Overlap between a heading and its body.** One way to judge whether the body of a section answers its heading is to see whether the words of the heading appear in the body. The share of sections whose heading words do not appear in the body has a median of 0.25 for human documents and 0.50 for AI documents. The third quartile of the human documents (0.42 to 0.50), however, overlaps the first quartile of the AI documents (0.36), so it does not become a rule. It is recorded under `[rejected]` in `corpus/baselines.toml`.

**Differences from the reference implementation.** The form with `key` or `main` fixes the number of the items that follow in the prose, the same as the other forms. It appears in 7 of 652 documents of the human reference corpus and in 8 of 200 Rust RFCs. A time-dependent word inside a list item is covered by the specification, and it was the reference implementation that differed from the specification.

### Consequences

Japanese documents get fewer findings for demonstratives and formal nouns. The detection rate on AI documents falls from 86.4% to 57.3% for demonstratives and from 94.2% to 71.8% for formal nouns. This is the price of fewer wrong findings on documents written by people.

A README or a how-to guide that contains `未実装` or `未対応` now gets a `structure/work-note` warning. The `design`, `decision`, and `log` document types do not.

The corpora are fetched with `research/corpus/fetch_native_ja.py` and `research/corpus/fetch_pre_llm_ja.py`. The fetched documents are not redistributed, and their sources are recorded in `NOTICE.md` and `provenance.tsv`.

## D-72 Japanese decision records reuse the design values, and the evidence for how-to headings is replaced with documents written by people

### Context

Three pieces of work remained after D-71: calibrating Japanese decision records, checking the English density metric, and checking where the how-to corpus came from.

Code search had found no Japanese decision record from before the cutoff. The reason `structure/heading-form` is off for the `howto` document type was a firing rate of 24.5% on 200 how-to guides collected from GitHub, and that corpus was suspected of containing AI writing.

### Decision

The Japanese thresholds of the `decision` document type reuse the values of the `design` document type. `ja.mattr100` is 0.64 and `ja.prose_ratio` is not applied.

The threshold and the word floor of `en.simile_marker_per_1k` are unchanged. No document type is exempted from it.

The decision to turn `structure/heading-form` off for the `howto` document type stands, and its evidence is replaced with values from documents confirmed to be written by people.

### Rationale

**Japanese decision records.** Commit search can filter by date, so repositories were found from commits that added a decision record before the cutoff. Of 126 repositories, 5 had a path for decision records and met the conditions for Japanese prose, which gave 9 documents.

| Metric | 9 decision records | 27 design documents |
|---|---|---|
| Median of `ja.mattr100` | 0.60 | 0.60 |
| `ja.mattr100` fires at 0.60 | 44.4% | 48.1% |
| `ja.mattr100` fires at 0.64 | 11.1% | 18.5% |
| Median of `ja.prose_ratio` | 0.47 | 0.61 |
| `ja.prose_ratio` fires at 0.75 | 88.9% | 66.7% |

Nine documents cannot be calibrated alone, but their distribution is almost the same as that of the design documents. For that reason the design values are reused. Not applying `ja.prose_ratio` matches the English side of the `decision` document type.

**The English simile marker.** The distribution of the value of each document was measured. Among documents above the word floor, the metric fires at 0.8 on 7.9% of the reference corpus, on 10.1% of the Rust RFCs, and on 86.5% of the AI documents, so the threshold is in a sound place. Among documents above the word floor, READMEs and ADRs fire at 68.0% and 69.2%. Only 50 of 240 READMEs and 13 of 190 ADRs are above the word floor, however, so the firing rate over all documents is 14.2% and 4.7%. This is within what D-43 decided to control with the word floor, and nothing changes.

**How-to headings.** The firing rate was measured again on how-to guides confirmed to be written by people.

| Corpus | Documents | Firing rate |
|---|---|---|
| How-to guides collected from GitHub (the former evidence) | 200 | 24.5% |
| How-to guides fetched at a commit before 2022-11-30 | 39 | 20.5% |
| Kubernetes task pages translated by people | 111 | 44.1% |
| Japanese original writing (not only how-to guides) | 223 | 14.3% |

Even on how-to guides confirmed to be written by people, the rule fires far above the 10% that counts as a fit. In other words, the doubt about the former corpus does not change the decision.

### Consequences

Japanese decision records get fewer findings from `ja.mattr100` and `ja.prose_ratio`. The sample is only nine documents, so the measurement should be repeated when a larger corpus of Japanese decision records exists.

This decision completes all the work that was listed in `TASKS.md`.

## D-73 The Japanese corpora grow from known owners and posting sites, and a column document type is added

### Context

The corpus of Japanese original writing added in D-71 held 223 documents from 13 repositories. Most of it was teaching material and books, and it had no organization READMEs and no casual articles. GitHub code search cannot filter by date, so it is an inefficient way to find documents written before the cutoff.

A source is useful only if it shows that a person wrote the document, that the document is not a translation, and what type of document it is. The following sources were tried.

- List the repositories of the owners that gave Japanese documents in the D-71 and D-72 corpora, and of organizations based in Japan, and fetch the content at a commit before 2022-11-30.
- Use the Qiita search API to select articles last updated before 2022-11-30, filtered by the number of stocks.
- Find the repositories that hold Zenn articles and fetch the content at a commit before 2022-11-30.

The public GitHub data on BigQuery was not used, because the working environment had no means of access to it.

### Decision

`research/corpus/fetch_snowball_ja.py`, `research/corpus/fetch_qiita_ja.py`, and `research/corpus/fetch_zenn_ja.py` are added to fetch the corpora. The content is taken as it was before 2022-11-30, as in D-71.

A `column` document type is added. It applies to casual articles, such as posts on a technical blog or a posting site. It has no required section. The type does not apply `structure/heading-form` or `register/rare-wago`, and it sets the Japanese thresholds to the following values.

| Metric | Default | `column` |
|---|---|---|
| `ja.mattr100` | 0.60 | 0.66 |
| `ja.demonstrative_per_1k` | 2.5 | 2.0 |
| `ja.list_ratio` | 0.25 | 0.35 |
| `ja.prose_ratio` | 0.75 | 0.65 |

The `readme` type no longer applies `ja.list_ratio` or `ja.demonstrative_per_1k`.

A defect is fixed in which `suikou check` with an absolute path resolved the plot path to the document itself.

### Rationale

**Documents fetched.** The counts for each source are as follows.

| Source | Documents | Origins |
|---|---|---|
| Fetch from known owners | 1,500 | 357 repositories |
| Qiita (more than 500 stocks) | 2,158 | 1,471 authors |
| Zenn | 702 | 238 repositories |

The fetch from known owners is heavily skewed toward a few owners. The measurements therefore use a sample of at most 15 documents from each owner. The sample holds 201 READMEs (46 owners), 84 blog posts (7 owners), and 420 other documents (49 owners). Only 10 decision records were found, and they were nearly the same documents as the nine in D-72. The 58 documents classified as design documents by a word in their path included many blog posts, so they were left out of the sample.

**Casual articles overlap with AI documents on the vocabulary metric.** The firing rates at the default thresholds are as follows.

| Metric or rule | Original writing (223) | Qiita (2,158) | Blog posts (84) | AI documents (150) |
|---|---|---|---|---|
| `ja.mattr100` | 24.7% | 67.8% | 79.8% | 69.3% |
| `register/rare-wago` | 61.4% | 73.9% | 66.7% | 68.7% |
| `structure/heading-form` | 14.3% | 30.6% | 17.9% | 14.7% |

The median of `ja.mattr100` is 0.58 for the original writing, 0.62 for Qiita, and 0.62 for the AI documents. The metric therefore responds to the kind of document as well as to the difference between people and AI. When a casual article is checked at the default thresholds, most articles written by people get a warning, in the same way as a document written by AI. This is the reason for the `column` type.

**The values for the `column` type.** The values were chosen on the Qiita articles and confirmed on the Zenn articles. The firing rates after the adjustment are as follows.

| Metric | Qiita | Zenn | Blog posts | AI documents |
|---|---|---|---|---|
| `ja.mattr100` | 10.6% | 5.1% | 13.1% | 18.0% |
| `ja.demonstrative_per_1k` | 12.7% | 11.3% | 16.7% | 36.0% |
| `ja.list_ratio` | 13.4% | 9.7% | 19.0% | 49.3% |
| `ja.prose_ratio` | 12.9% | 10.3% | 13.1% | 78.0% |

The values calibrated by `suikou baseline` were not adopted. At the calibrated value of 0.717 for `ja.mattr100`, the AI documents fire at 3.3%, and no power of detection is left. Even at 0.66, `ja.mattr100` separates people and AI only slightly. The column for AI documents shows documents that were generated as technical documents. Documents generated as columns were not measured.

`register/rare-wago` reports native Japanese words that professional technical documents do not use. Casual articles use such words freely, so the rule does not fit them.

**The README metrics.** With the `readme` type applied to 201 Japanese READMEs from before 2022-11-30, `ja.list_ratio` fired on 59.2% and `ja.demonstrative_per_1k` on 32.8%. The medians are 0.30 and 2.45 for the READMEs and 0.35 and 1.92 for the AI documents, so the distributions overlap. On these metrics a README written by a person looks like a document written by AI. Even when `ja.list_ratio` is loosened to 0.70, the rate is 9.0% for the READMEs and 10.0% for the AI documents, and no power of detection is left.

No boundary can be drawn, so no value was chosen and the metrics are not applied. This agrees with the adjustment in D-41 that loosens `ja.prose_ratio` to 0.20. The user agreed to this treatment.

**The defect in the plot path.** It was found because `structure/plot-mismatch` fired on 49.9% of the Qiita articles. `Path::join` in Rust discards the base path when it is given an absolute path. A document checked by its absolute path was therefore compared with its own `## ` lines instead of a plot. An absolute path is now made relative to the working directory before it is joined.

### Consequences

Japanese READMEs no longer get findings from `ja.list_ratio` and `ja.demonstrative_per_1k`. The false `structure/plot-mismatch` findings on documents checked by an absolute path are gone.

The `column` type does not adjust the English thresholds, because no corpus of casual English articles was measured.

In the sample of 420 documents with no declared document type, the default thresholds fire more often than on the 223 documents of original writing: 41.0% for `ja.mattr100`, 41.4% for `ja.prose_ratio`, 40.7% for `ja.list_ratio`, and 27.9% for `ja.demonstrative_per_1k`. The sample mixes different kinds of documents, such as how-to guides and reading notes, so the default thresholds were not changed. The remaining work is listed in `TASKS.md`.

The fetched documents are not redistributed. Their sources are recorded in `provenance.tsv` on each fetch.

## D-74 The Japanese default thresholds are set again from documents written before 2022-11-30, and the detection power of the column type is confirmed

### Context

In the sample of 420 documents with no declared document type that D-73 fetched, the default thresholds fired more often than on the 223 documents of original writing. It was not known whether the cause was the thresholds or the kind of document.

The thresholds of the `column` type were chosen from the firing rates of articles written by people. The rates for AI were taken from documents generated as technical documents, and the English thresholds were not adjusted.

The user also asked for two points to be examined. A README should let the reader try the software at once: is that checked? Do popular documents differ from unpopular ones in how they are written?

### Decision

The Japanese default thresholds change to the following values.

| Metric | Before | After |
|---|---|---|
| `ja.mattr100` | 0.60 | 0.62 |
| `ja.prose_ratio` | 0.75 | 0.65 |
| `ja.list_ratio` | 0.25 | 0.35 |
| `ja.demonstrative_per_1k` | 2.5 | 1.5 |

For Japanese, the `column` type keeps only the value of 0.66 for `ja.mattr100` and the excluded rules. Its adjustments of `ja.demonstrative_per_1k`, `ja.list_ratio`, and `ja.prose_ratio` are removed, because the defaults are now the same as, or looser than, the values chosen in D-73. For English, the type sets `en.mattr100` to 0.76.

The documents of this repository stay under the earlier default values, which `.suikou/profile.toml` applies.

No rule is added to report a README that has no code block near its top. No rule is derived from the difference in popularity.

### Rationale

**Firing rates for each kind of document.** The sample of 420 documents was split into kinds by words in the repository name and the path, with `research/corpus/split_snowball_docs.py`. The firing rates at the earlier thresholds are as follows.

| Metric | Original writing (223) | Teaching (166) | Product (151) | Notes (65) | Articles (38) |
|---|---|---|---|---|---|
| `ja.mattr100` | 24.7% | 36.7% | 33.1% | 53.8% | 68.4% |
| `ja.prose_ratio` | 30.0% | 34.9% | 43.7% | 60.0% | 28.9% |
| `ja.list_ratio` | 31.4% | 34.9% | 43.7% | 58.5% | 23.7% |
| `ja.demonstrative_per_1k` | 12.1% | 25.9% | 25.2% | 29.2% | 44.7% |

Notes and articles fire often because they are a different kind of document. Teaching documents, however, are the same kind as the corpus of D-71, and they still fired at 25.9% to 36.7%. The corpus of D-71 was skewed toward 13 repositories. Its median demonstrative density was 5.53, while the teaching documents from 62 repositories have a median of 3.34. The default thresholds were therefore too strict for documents written by people.

**Firing rates after the change.** The values were chosen from the distributions of the teaching and product documents. The user selected the values.

| Metric | After | Teaching | Product | Human translation (798) | AI documents (150) |
|---|---|---|---|---|---|
| `ja.mattr100` | 0.62 | 18.1% | 15.9% | 10.9% | 50.0% |
| `ja.prose_ratio` | 0.65 | 22.9% | 33.1% | 16.4% | 78.0% |
| `ja.list_ratio` | 0.35 | 21.1% | 31.1% | 22.6% | 49.3% |
| `ja.demonstrative_per_1k` | 1.5 | 14.5% | 15.9% | 1.8% | 25.3% |

The human distributions of `ja.prose_ratio` and `ja.list_ratio` are wide. The first quartile of the prose ratio in the product documents is 0.55, and no value brings the firing rate into the range of 10% to 15%. For `ja.prose_ratio`, where the gap to the AI documents is large, keeping the power of detection was given priority.

**The detection power of the column type.** Articles written by AI were fetched from commits that carry the attribution of Claude Code. Only articles whose every commit carries the attribution were kept, which gave 84 articles from 32 repositories. They are fetched with `research/corpus/fetch_ai_columns_ja.py`. The firing rates under the `column` type are as follows.

| Metric | Qiita (2,158) | Zenn (702) | AI articles (84) |
|---|---|---|---|
| `ja.mattr100` | 10.6% | 5.1% | 39.3% |
| `ja.renyo_te_ratio` | 9.9% | 8.1% | 38.1% |
| `ja.prose_ratio` | 12.9% | 10.3% | 25.0% |
| `ja.demonstrative_per_1k` | 7.9% | 6.8% | 17.9% |
| `ja.renyo_per_1k` | 2.0% | 4.8% | 17.9% |
| `ja.list_ratio` | 13.4% | 9.7% | 14.3% |

D-73 was concerned that `ja.mattr100` separated people and AI only slightly at 0.66. Compared on the same kind of document, the median is 0.65 for the AI articles and 0.60 for the human articles, and at 0.66 the firing rates differ by a factor of four to eight. The adjustment of the `column` type therefore stays. `ja.list_ratio` does not separate people and AI in articles.

**The English threshold of the column type.** English articles from before 2022-11-30 were fetched from the blog repositories of people and organizations. Of 800 repositories examined, 59 gave 240 articles. They are fetched with `research/corpus/fetch_blog_en.py`.

| Source | Documents | Median `en.mattr100` | Fires at 0.71 | Fires at 0.76 |
|---|---|---|---|---|
| English blog posts | 240 | 0.71 | 49.6% | 8.8% |
| Reference corpus | 652 | 0.64 | 15.0% | 9.0% |
| AI documents | 200 | 0.75 | 77.5% | 45.0% |

As in Japanese, about half of the casual articles fire at the default threshold. The value of 0.76 is the same as for the `design` type. `en.prose_ratio` fires on 15.8% and is not adjusted. The AI documents were written as technical documents, and English articles written by AI were not measured.

**Examples in a README.** How early a README shows a runnable example was measured by the position of its first code block, with `research/structure/readme_quickstart.py`.

| Corpus | Documents | Has a code block | Has one within the first 30 lines |
|---|---|---|---|
| Well-known OSS in English | 240 | 63.3% | 9.6% |
| Japanese, before 2022-11-30 | 201 | 59.7% | 34.3% |
| AI in English | 69 | 69.6% | 37.7% |
| AI in Japanese | 38 | 86.8% | 44.7% |

About 40% of the READMEs written by people have no code block, and the AI READMEs show an example earlier. As a check, it would fire on many human READMEs and pass the AI documents. The candidate is therefore recorded under `[rejected]` in `corpus/baselines.toml` and is not made a rule. For the `readme` type, `plot` and `brief` present the sections in the order of what it is, installation, and usage, and ask for one working example under usage. This guidance does not change.

**Popularity and writing.** The Qiita articles were compared in tiers of fewer than 3 stocks, 50 to 200 stocks, and more than 500 stocks. To remove the effect of length, only articles with 1,500 to 6,000 characters of prose were compared, with `research/corpus/popularity_features.py`.

| Feature | Fewer than 3 | 50 to 200 | More than 500 |
|---|---|---|---|
| Median characters of prose (all articles) | 1,630 | 4,138 | 4,762 |
| Headings per 1,000 characters | 2.47 | 3.01 | 3.31 |
| Articles with a table | 13.1% | 16.5% | 17.9% |
| Articles with a lead | 55.0% | 58.6% | 60.3% |
| Median characters in a sentence | 46 | 46 | 43 |
| Median characters in a paragraph | 66 | 70 | 65 |

Popular articles are about three times as long, and their headings are denser. The lengths of sentences and paragraphs do not differ. The presence of a closing section or of a code block did not follow the order of popularity.

The same comparison was made for READMEs. For repositories with fewer than 10 stars, 10 to 99 stars, and 100 stars or more, the median characters of prose are 1,528, 2,115, and 2,745, and the links per 1,000 characters are 2.51, 4.21, and 5.72. In contrast, the READMEs that have a code block within the first 30 lines are 39.4%, 39.3%, and 14.6%, so popular READMEs have one less often. The README tiers hold only 41 to 89 documents, so this is read as a tendency only.

Popularity also depends on the subject and on how well known the author is. The differences in length and heading density do not show that writing differently, for example with more headings, makes a document popular. No rule is therefore derived from this result.

### Consequences

Japanese documents get fewer findings from `ja.mattr100`, `ja.prose_ratio`, `ja.list_ratio`, and `ja.demonstrative_per_1k`. Detection on AI documents also falls: from 69.3% to 50.0% for `ja.mattr100`, and from 39.3% to 25.3% for `ja.demonstrative_per_1k`.

The checks on the documents of this repository do not change.

This decision completes T61 to T63 in `TASKS.md`. The remaining work is listed as T64 and T65.

The fetched documents are not redistributed. Their sources are recorded in `provenance.tsv` on each fetch.

## D-75 The English threshold of the column type is confirmed on English articles written by AI

### Context

D-74 set `en.mattr100` to 0.76 for the `column` type. The AI firing rate of 45.0% behind that value came from documents written as technical documents. In Japanese, articles written by AI gave a rate far from that of technical documents, so the English value also had to be confirmed on the same kind of document.

### Decision

The value of 0.76 for `en.mattr100` in the `column` type stays. The `column` type does not apply `en.prose_ratio`.

### Rationale

English articles written by AI were fetched from commits that carry the attribution of Claude Code. Only articles whose every commit carries the attribution were kept, which gave 144 articles from 51 repositories. They are fetched with `research/corpus/fetch_ai_columns_en.py`. The firing rates under the `column` type are as follows.

| Metric | Human articles (240) | AI articles (144) |
|---|---|---|
| `en.mattr100` | 8.8% | 36.8% |
| `en.simile_marker_per_1k` | 10.0% | 18.1% |
| `en.prose_ratio` | 15.8% | 12.5% |

The median of `en.mattr100` is 0.71 for the human articles and 0.75 for the AI articles. At 0.76 the firing rates differ by a factor of about four, so the threshold has power of detection. At the default of 0.71, 49.6% of the human articles and 81.2% of the AI articles fire.

`en.prose_ratio` does not separate people and AI in articles. The median is 0.94 for the human articles and 0.86 for the AI articles, and the human articles fire more often. In technical documents the metric fires on 54.0% of the AI documents, for example where prose is broken into lists, but that tendency does not appear in articles. A metric with no power of detection would warn on 15.8% of the human articles, so the `column` type does not apply it. The user decided this treatment.

### Consequences

English articles no longer get findings from `en.prose_ratio`. This decision completes T64 in `TASKS.md`.

## D-76 The corpora of Japanese decision records and design documents could not be enlarged, and the values of D-71 and D-72 stay

### Context

The Japanese adjustments of the `decision` and `design` types rest on 10 decision records and 27 design documents. The sources of D-73 did not add to them, so the work of fetching at least 50 of each and measuring again was left open.

### Decision

The Japanese adjustments of the `decision` and `design` types keep the values of D-71 and D-72. Further fetching from public repositories stops.

### Rationale

Repositories whose description holds a Japanese word were searched widely with the repository search. Searching for each pair of a word and a year of creation gave 17,798 candidate repositories. With the candidates for words about documents (design, specification, architecture, documentation) placed first, 3,000 repositories were examined. Japanese Markdown under the paths of decision records and design documents was fetched from the tree at the last commit before 2022-11-30, with `research/corpus/fetch_typed_ja.py`.

| Kind | Documents | Repositories |
|---|---|---|
| Decision records | 0 | 0 |
| Design documents | 25 | 9 |

The 25 design documents include some that are not proposals, such as guidelines for the look of a screen and worked examples of control. The number usable for measurement does not exceed the 27 of D-71.

The sources tried from D-71 to this decision are as follows.

| Source | Decision records | Design documents |
|---|---|---|
| Code search (D-71) | 0 | 27 |
| Commit search (D-72) | 9 | Not covered |
| Fetch from known owners (D-73) | 10 (nearly the same documents as D-72) | Could not be told from a word in the path |
| Search for repositories with a Japanese description | 0 | 25 (including documents that are not proposals) |

Whatever the source, only about 10 Japanese decision records published before 2022-11-30 are found. The likely reason is that the practice of writing decision records in Japanese spread late, and that such records are seldom placed in a public repository. The public GitHub data on BigQuery was not tried, because the working environment had no means of access to it. Judging from the yield of the 3,000 repositories, however, the result is unlikely to change much.

### Consequences

The Japanese adjustment of the `decision` type stays at values chosen from a small sample. A user whose documents fire often can adjust it under `[doctype.decision]` in `.suikou/profile.toml`.

This decision completes T65 in `TASKS.md`.

## D-77 ratchet is not adopted as a dependency, and set phrases for each document type are collected from documents written by people

### Context

The user asked for two points to be examined. Can ratchet, an open-source tool that makes agents keep the instructions in files such as `SKILL.md`, be used in this project? Can typical phrases for each document type be collected, in addition to single words?

ratchet ([itsthecsguy/ratchet](https://github.com/itsthecsguy/ratchet), MIT) is a CLI that turns the instructions written in `CLAUDE.md`, `AGENTS.md`, and `SKILL.md` into rules and enforces them in the hooks of an agent before a tool runs. It also has `ratchet lint`, which checks the instruction files themselves.

### Decision

ratchet is not adopted as a dependency. No ratchet rule is written into the instruction files of this repository. After ratchet becomes stable, the question of documenting how to call the suikou check from a ratchet rule is examined again.

Set phrases for each document type are extracted from documents written by people before 2022-11-30 and collected in `corpus/phrases/ja.toml`. The phrases collected are sentence endings and sentence openings up to the first comma. `brief` and `check` do not use the list yet.

### Rationale

**The evaluation of ratchet.** The evaluation rests on the README and the architecture document. The binary was not run.

| Aspect | Content |
|---|---|
| What it can enforce | Shell commands, file writes and reads, tool calls, line checks on a diff, and whether tests were run at the end |
| What it cannot enforce | Instructions that need judgment, such as style. `ratchet lint` only classifies them as prose |
| Supported agents | Nine, including Claude Code, Codex CLI, Cursor, and Gemini CLI |
| Maturity | Published on 2026-11-28; at the time of the evaluation, v0.1.2, 17 commits, and three contributors |

Most of the instructions in this repository concern style and structure, which ratchet cannot enforce. Checking style is the role of suikou itself. Only a few instructions can be enforced, for example that lindera is not called outside `tokenizer.rs`, that dependency versions are pinned with `=`, and that `suikou check` is run after a document changes.

The reason for not adopting it is maturity. It was published days ago, and the README and the architecture document disagree in places. The README says a check by a command (`check: { command: ... }`) can be enforced, while the architecture document says it is treated as unsupported. While the rule format is likely to change, writing rules into the instruction files would create work to keep up with it.

The part worth examining again is the harness layer. The hook of suikou supports Claude Code only. A ratchet rule for the end of a session, which requires a given command to have been run after documents change, could enforce `suikou check` across nine agents.

**The collection of set phrases.** A sentence ending shows the form of a predicate, and a sentence opening shows how sentences are connected. To cut at morpheme boundaries, `crates/suikou-core/examples/phrase_tails.rs` prints the morpheme sequences and `research/phrases/extract_ja.py` aggregates them. Cutting by characters alone was also tried, but it mixed in fragments that start inside a word.

A candidate is kept only when at least 5% of the owners in the document type, and at least five owners, use it. Owners are counted instead of documents, so that the habit of one author and copies of one document count once. The strength of a phrase is the share of owners in the document type divided by the share across all the other document types, and phrases at 1.5 or more are kept.

| Document type | Owners | Phrases | Examples |
|---|---|---|---|
| `readme` | 43 | 35 | を実行してください, を推奨します, ご利用ください |
| `howto` | 25 | 25 | を選択します, が表示されます, をクリックします |
| `design` | 14 | 4 | すること, を行う |
| `column` | 2,323 | 32 | と思いました, まとめました, 幸いです |
| Teaching material and books | 28 | 45 | について学びます, を書いてみましょう, このとき、 |

`overview` was left out. The overview documents fetched with code search include many copies of translated documents, and sentences of particular documents came out at the top as they were. `decision` has only five owners, and no candidate remained. Teaching material and books are not a document type, but they are in the list as a baseline to compare the other types with.

Translated documents are excluded, so that the style of translation is not collected as set phrases. This exclusion showed that the 27 design documents of D-71 include one translated document, and the 39 how-to guides include four. The numbers are small, so the values of D-71 and D-72 do not change.

The list is not used from `brief` yet, because nobody has reviewed the phrases that were extracted mechanically. For example, the phrase for "is not supported" near the top of `readme` is content that READMEs often state more than a phrase to reuse.

### Consequences

`corpus/phrases/ja.toml` holds no sentence of any particular document. It holds only phrases of seven morphemes or fewer that at least five owners share.

Collecting English set phrases, and reviewing the list and printing it from `brief`, are listed in `TASKS.md`.

## D-78 ratchet is adopted as an optional tool, and the instructions a machine can verify become rules

### Context

D-77 decided not to adopt ratchet because of its maturity. That evaluation rested on the README and the architecture document only, and the binary was not run. The user asked that ratchet be adopted if maturity was the only reason, that changes be proposed to ratchet where it is immature, and that it not become a required dependency.

### Decision

The decision of D-77 about ratchet is revised, and ratchet is adopted as an optional tool. The instructions in `CLAUDE.md` that a machine can verify are kept as rules in `.ratchet/checks.yaml`. A developer who has ratchet installed wires the hooks with `ratchet sync`. CI and the build do not depend on ratchet.

No ratchet rule block is written into the instruction files. The rules live only in `.ratchet/checks.yaml`.

### Rationale

ratchet v0.1.2 was built from source and run in this repository. The only command that connects to the network is `ratchet update`, which updates the tool itself.

| Rule | Kind | Behaviour confirmed |
|---|---|---|
| `lindera-only-in-tokenizer` | Check on added lines | When `use lindera::` is added outside `tokenizer.rs`, `ratchet check --staged` reports it |
| `pin-exact-versions` | Check on added lines | `regex = "1.13"` is reported. A package field such as `version = "0.6.0"` is not |
| `tests-fresh` | Check at the end | When `crates/` changes and the session ends without `cargo test --all`, the Stop hook reports it |
| `docs-checked` | Check at the end | When a document changes and the session ends without `suikou check`, it is reported. After the command is run, it is not |

The rule file is kept apart from the instruction files so that a change in the rule format is fixed in one place. Agents do not read `.ratchet/checks.yaml`, so it uses no context either.

It is optional for two reasons. ratchet was published days ago, and its format may change. Also, developers without ratchet, and CI, must not be affected by the presence of the rule file.

The disagreement between the README and the architecture document that D-77 named was confirmed. A check by a command (`check: { command: ... }`) is parsed but not run, so the README is ahead of the implementation.

**An estimate of the effect.** The rules were applied to past work to estimate how often they would have acted.

| Rule | Method | Result |
|---|---|---|
| `lindera-only-in-tokenizer` and `pin-exact-versions` | `ratchet audit` examined 178 commits | No violation |
| `docs-checked` | Of 244 turns in the session records, the 147 turns that changed a document were examined | 37 turns (25.2%) ended without `suikou check` after the last change |
| `tests-fresh` | In the same records, the 105 turns that changed `crates/` were examined | 17 turns (16.2%) ended without `cargo test` after the last change |

The rules that check added lines had no violation in the past, so their effect is limited to preventing a future one. The rules at the end would have reported on 16% to 25% of the turns. These numbers are an upper bound, however. They include turns that ended with a question to the user or while a background job was running, and changes that need no check, for example the removal of trailing spaces. The changes were also inferred from the text of the tool calls, which is not exact.

`SKILL.md` does not need to be written in English. When `ratchet lint` was run on a `CLAUDE.md` with the same instructions in English, it found 11 claims and offered a candidate rule (`tests-fresh`) for one of them. What it gives is a list of the instructions that can become rules, and in this repository they have already been made rules by hand. The detection of missing paths and broken links works for Japanese instructions too. Enforcement comes from `.ratchet/checks.yaml`, so it does not depend on the language of the instructions.

**Limits found while confirming the behaviour.** The following are candidates for changes to propose to ratchet.

| Limit | Content |
|---|---|
| Japanese instructions are not recognized as claims | `ratchet lint` found no claim in `CLAUDE.md` and the three `SKILL.md` files. The detection depends on English words such as Always and Never |
| The check at the end confirms only that a command ran | `suikou check` returns exit code 0 even with warnings, so a pass cannot be confirmed. This is also an issue on the suikou side |
| The check at the end does not match files to runs | When several documents change, one run on any one of them satisfies the rule |
| The README and the guide disagree | The README says a check by a command can be enforced, and the guide says it is not run |

### Consequences

For a developer who installs ratchet and runs `ratchet sync`, the rules above work in the hooks of the agent. Other environments are not affected.

Before suikou users can be shown how to enforce `suikou check` with ratchet, suikou needs a way to return, as an exit code, whether a check passed. That work and the proposals to ratchet are listed in `TASKS.md`.

## D-79 `suikou check` gains an exit code that fails on warnings, and a subject is fixed for an exercise written from scratch each time

### Context

The exit code of `suikou check` is 1 only when an error is present. It stays 0 while warnings remain, so a pass had to be judged by counting the findings. The ratchet rule `docs-checked` adopted in D-78 could likewise confirm only that `suikou check` was run. In this project a commit was made twice with a warning overlooked, although the check had been run.

There was also no way to compare, under the same conditions, how a change to `brief` or to a threshold affects the work of writing a document.

### Decision

`suikou check` gains `--fail-on error|warning`. The default is error, so the default exit code does not change. With `--fail-on warning`, the command returns 1 when at least one error or warning is present.

The ratchet rule `docs-checked` requires a successful `suikou check --fail-on warning` as evidence.

The subject of the exercise is fixed in `research/exercise/tsubame.md`. It holds the facts of a fictional tool and the list of documents to write. On each run the documents are written from scratch, and the number of findings for each draft is recorded in `research/exercise/results.tsv`.

### Rationale

**The exit code.** The default stays as it is because the hooks decide from the default exit code whether to send a document back. Sending it back on a warning would stop the work even for findings that are given for reference. `--fail-on warning` is passed only where a pass has to be confirmed.

ratchet matches the words of the command a rule requires in order. Only a run with the option before the path, as in `suikou check --fail-on warning <path>`, therefore counts as evidence.

**The first run of the exercise.** The five documents were written after reading the output of `brief`, with no check along the way. The built-in profile was used for the check.

| Document | Findings in the first draft | Breakdown | Second draft |
|---|---|---|---|
| `readme.md` | 5 | `register/rare-wago` 3, `register/prefer-katakana` 2 | 0 |
| `howto.md` | 7 | `ja.renyo_per_1k`, `register/rare-wago` 4, `register/prefer-katakana` 2 | 0 |
| `design.md` | 28 | `register/rare-wago` 15, `register/prefer-katakana` 13 | 0 |
| `decision.md` | 1 | `register/prefer-katakana` 1 | 0 |
| `column.md` | 2 | `register/prefer-katakana` 2 | 0 |

Of the 43 findings in the first drafts, all but one document metric came from the word rules. No structure rule and no M rule fired. The instructions that `brief` gives as sentences were therefore kept in the first draft, and what remains is the words that `brief` cannot list in full.

Some of the word findings look like errors on the side of the rules.

| Finding | Content |
|---|---|
| `記録→ログ` | Fired on the verb use, as in recording a state. `design.md` alone has eight |
| `直す` | Fired on the second element of compound verbs such as 開き直す and 圧縮し直す |
| `日付` | Fired on an ordinary technical word for a date |
| `切り替え` | Fired on a term that the subject itself gives |

To clear them, the verb for recording was rewritten as the verb for saving, and the compound verb for reopening was rewritten with an adverb. These rewrites serve the rules, and they cannot be said to improve the documents. Examining this point is listed in `TASKS.md`.

### Consequences

CI and hooks can judge a pass from the exit code. The procedures in `CLAUDE.md`, the skills, and the design document were revised to use the option.

The record of the exercise holds only one run. It is run again whenever `brief` or a threshold changes, and the numbers of findings in the first drafts are compared.

## D-80 `register/prefer-katakana` does not report a kango used as a verb

### Context

In the exercise of D-79, `register/prefer-katakana` reported `記録→ログ` on a verb use, as in recording a state. `register/rare-wago` fired on the second element of the compound verb 開き直す and on 日付 and 失う. These findings were more than half of the findings in the first drafts, so it had to be confirmed whether they were errors in the rules.

### Decision

`register/prefer-katakana` does not report a kango that is followed by する or できる.

`register/rare-wago` does not change.

### Rationale

Each finding was measured on documents written by people.

**A kango used as a verb.** The pair table was built from correspondences between nouns. 記録する is an action, and nobody writes ログする. The findings followed by する or できる were counted.

| Corpus | Findings of `記録→ログ` | Of which verb use |
|---|---|---|
| Human translation (798) | 65 | 55 |
| Original writing (223) | 25 | 20 |
| Teaching (166) | 11 | 9 |
| Product (151) | 40 | 23 |
| AI documents (150) | 181 | 70 |

Even in the human translations that the pair table was built from, most of the findings were the verb use. For `検査→テスト`, 14 of 24 findings were the verb use. After the exclusion, the share of documents on which the rule fires is as follows.

| Corpus | Before | After |
|---|---|---|
| Human translation | 25.7% | 21.8% |
| Original writing | 43.0% | 39.5% |
| Teaching | 30.7% | 28.9% |
| Product | 33.1% | 32.5% |
| AI documents | 75.3% | 72.0% |

**The findings on native Japanese words.** 直す did not appear among the words most often reported in human documents. In the AI documents it was reported in 11 documents and ranks third. 失う and 日付 do not appear near the top in human documents either. Repeating these words in the first drafts of the exercise was therefore writing like an AI document, for example the repeated use of 直す as the second element of a compound verb, and the rule worked as intended. The measurement did not support the view of D-79 that these were errors in the rule.

**The effect on the exercise.** The first drafts of the first run were scored again with the changed rule. The findings fell from 43 to 35. Of the remaining 35, 22 are findings on native Japanese words.

### Consequences

`register/prefer-katakana` no longer reports a kango where it is used as a verb. Findings where it is used as a noun do not change.

This decision completes T70 in `TASKS.md`.

## D-81 The ratchet rule for documents runs the check itself, and an error in D-78 is corrected

### Context

D-78 and D-79 used a ratchet rule for the end of a session (freshness) to confirm that `suikou check` had been run after a document changed. With the rule enabled during real work, a report that the documents were unchecked appeared although the check had been run.

D-78 also recorded that a check by a command (`check: { command: ... }`) is parsed but not run. That statement came from the chapter on limits in the guide, and it was not confirmed by running the tool.

### Decision

The statement in D-78 is corrected. ratchet v0.1.2 runs a check by a command at the end of a session.

The rule `docs-checked` is removed, and the rule `docs-pass` is added. When a session ends with a changed document, `docs-pass` runs `suikou check --fail-on warning` on all the documents and reports the findings if the check fails.

The constraint recorded in D-79, that the option is written before the path, does not apply to `docs-pass`.

### Rationale

**The cause of the false report.** A freshness rule takes the exit code of a command the agent ran as evidence. When the check command is followed by `; echo "exit $?"` or piped into `grep`, ratchet cannot determine the exit code of the command itself, so it does not count the run. That treatment is correct. From the side that ran the check, however, the reason for the report cannot be seen.

**Confirming the check by a command.** The source shows that `check: { command: { run: ... } }` is run in the hook at the end of a session. The following behaviour was confirmed in a scratch clone.

| Case | Result |
|---|---|
| A document changes and the check passes | Nothing is reported. Checking every document took 0.47 seconds |
| A document changes and the check fails | The head of the output of `suikou check` is reported after the text of the rule |
| No document changes | The check is not run |

The chapter on limits in the guide says a check by a command is not run, but that text is older than the implementation. D-78 adopted it without confirming it.

**The reason for the switch.** `docs-pass` runs the check itself, so it does not depend on how the agent wrote a command. A check that was forgotten and a check that was run with a warning overlooked are both caught by the same rule. `tests-fresh` stays a freshness rule, because the tests take tens of seconds and are too heavy to run at every end of a session, for example after a one-line change.

### Consequences

For a developer who ran `ratchet sync`, `suikou check` runs whenever a session ends with a changed document.

The proposals to ratchet change. Recognition of Japanese instructions is not proposed, because another user has already opened a pull request for it. The candidates are matching the options a rule requires wherever they stand, and fixing the outdated text in the guide.

The first was submitted on 2026-12-02 as [pull request #9](https://github.com/itsthecsguy/ratchet/pull/9). The second was offered in the description of the same pull request. This completes T69 in `TASKS.md`.

## D-82 `brief` prints set phrases, and English set phrases and an English style skill are added

### Context

D-77 collected Japanese set phrases for each document type in `corpus/phrases/ja.toml`, but `brief` did not use them. English set phrases had not been collected. There was also no English counterpart to `ja-style`, the skill for Japanese style.

### Decision

English set phrases are collected in `corpus/phrases/en.toml`. For English the unit is the first two to four words of a sentence.

The phrases chosen from the collected lists are bundled in `crates/suikou-core/data/phrases.toml`, and `suikou brief --doctype <type>` prints them. Nothing is printed for a document type with no phrases, or when no document type is given.

A skill for English style is added as `skills/en-style/SKILL.md`.

### Rationale

**The unit for English.** In English the predicate comes early in the sentence, so the words that open a sentence show the form of an expression, where Japanese shows it at the end. `We will` shows how a decision is stated, and `For example,` shows how sentences are connected. The conditions for a candidate are the same as for Japanese: at least 5% of the owners in the document type and at least five owners use it, and it is used at least 1.5 times as often as in the other document types.

The distinct sentences that hold a candidate are also counted, so that a template sentence, and a document copied into repositories with different names, count once. In the first extraction, sentences from a copied how-to guide and from the template of Kubernetes proposals filled the top of the list.

| Document type | Corpus | Owners | Examples |
|---|---|---|---|
| `readme` | READMEs of well-known OSS | 199 | to run, please see, check out |
| `howto` | How-to guides from before 2022-11-30 | 75 | make sure, ensure that, verify that |
| `design` | Rust RFCs | 200 | we may want to, one alternative |
| `decision` | Public ADRs | 27 | we will, we need to, in order to |
| `column` | Blog posts from before 2022-11-30 | 57 | in this post, let's start |

For the READMEs, the Rust RFCs, and the ADRs, the time at which the content was fixed was not confirmed. Unlike the Japanese list, these may include sentences written after LLMs became common.

**The criteria for the bundled phrases.** The lists are extracted mechanically, and they mix phrases worth reusing with phrases that are only content often found in that document type. The phrases were chosen by the following criteria.

- Choose a phrase that shows the form of a predicate or how sentences are connected. Such a phrase can be used whatever the subject is.
- Do not choose a phrase that states content, for example the Japanese phrase for "is not supported", which READMEs often state.
- Do not choose a phrase that holds the name of a particular corpus. `this rfc` fits only a Rust RFC.
- Do not add a phrase that is not in the lists. A test confirms that every bundled phrase is in the lists.

The chosen phrases cover `readme`, `howto`, `design`, and `column` in Japanese, and `readme`, `howto`, `design`, `decision`, and `column` in English. The user has not reviewed this choice. The review is listed in `TASKS.md`.

**The reason for printing them from `brief`.** `brief` lists the forms to avoid but does not show the forms to write. In the exercise of D-79, the instructions about structure and maintainability were kept in the first drafts, while findings on words remained. Whether showing examples of phrases helps a first draft has not been measured. The exercise is used to examine it.

**The English style skill.** `en-style` has the same structure as `ja-style`: the verification steps, the values to meet, building a paragraph, expressions to avoid, and the evidence for the conventions. Only conventions and numbers that were already measured are used. The values to meet are the thresholds of the built-in profile. The guidance on relations between sentences, examples, and short sentences rests on the values that D-67 measured on English corpora. These are guidance and not `check` rules.

### Consequences

The output of `suikou brief --doctype <type>` gains a chapter of phrases. `brief` over MCP returns the same output.

This decision completes T66 in `TASKS.md`.

## D-83 ratchet is not adopted

### Context

D-78 adopted ratchet as an optional tool, and D-81 changed the rule for documents so that it runs the check itself. To decide whether to keep it, the documents of the same subject were written from scratch with ratchet enabled and with it disabled, and the results were compared.

### Decision

ratchet is not adopted. `.ratchet/checks.yaml` and the chapter on ratchet in the development page are removed. This decision withdraws the decisions of D-78 and D-81 about ratchet.

`suikou check --fail-on warning` (D-79) stays, because it does not depend on ratchet.

### Rationale

The five documents of the exercise subject (D-79) were written by separate sessions that had no earlier context. Both got the same instructions: read `brief` before writing, and revise until `suikou check --fail-on warning` shows no error and no warning. The only difference was the ratchet rule. With ratchet enabled, an attempt to finish while a document fails the check is refused.

| Item | With ratchet | Without ratchet |
|---|---|---|
| Errors and warnings in the final drafts | 0 | 0 |
| Runs of `suikou check` | 6 | 7 |
| Times ratchet refused the end of the session | 0 | Not applicable |
| Time taken | 145 seconds | 190 seconds |

Both sessions followed the instructions, repeated the check themselves, and finished only after it passed. ratchet never had to intervene. When the instructions already give the checking procedure, therefore, the ratchet rule did not change the result.

The user read both sets of documents and found the set written without ratchet more natural. ratchet did not intervene even once, so one run of each cannot show whether that difference comes from ratchet. No effect that would justify keeping it was found, however.

In the estimate of D-78, too, the rules that check added lines had no violation in the past 178 commits. There is no reason to maintain a tool whose effect cannot be confirmed while its format is not yet stable, for example through the changes between its first releases.

### Consequences

This repository does not depend on ratchet. The pull request submitted to ratchet (D-81) is a fix for other users of ratchet and is not affected by this decision.

The results of the second run of the exercise are recorded in `research/exercise/results.tsv`.

## D-84 The corpora of English READMEs and Rust RFCs are confirmed against their content before 2022-11-30

### Context

The English adjustments of the `readme` and `design` types (D-41, D-43) were derived from 240 READMEs of well-known OSS and 200 Rust RFCs. Both corpora held the content as it was when fetched, and the time at which the content was fixed had not been confirmed. The collection of set phrases in D-82 used the same corpora.

### Decision

The English adjustments of the `readme` and `design` types do not change.

The collection of set phrases and sentence frames uses corpora limited to content from before 2022-11-30. The public ADRs stay a corpus whose time is not confirmed.

### Rationale

The same documents were fetched again as they were at the last commit before 2022-11-30, with `research/corpus/fetch_pre_llm_en.py`.

| Corpus | Original count | Existed before 2022-11-30 |
|---|---|---|
| READMEs of well-known OSS | 240 | 176 |
| Rust RFCs | 200 | 87 |

For 59 of the READMEs, the repository itself was created after 2022-11-30. 113 of the Rust RFCs had not been accepted by then. A quarter to a half of the original corpora was therefore written after LLMs became common.

The distributions of the metrics did not change, however.

| Metric | READMEs (240) | READMEs (176) | RFCs (200) | RFCs (87) |
|---|---|---|---|---|
| Median `en.mattr100` | 0.73 | 0.73 | 0.69 | 0.69 |
| `en.mattr100` firing at the default threshold | 70.0% | 65.3% | 19.5% | 17.2% |
| `en.mattr100` firing with the document type applied | 6.2% | 9.1% | 0.0% | 0.0% |
| `en.prose_ratio` firing with the document type applied | 7.1% | 6.2% | 4.5% | 4.6% |

With the time limited, the firing rates differ by three points at most, so there is no reason to change the adjustments of D-41 and D-43.

The ADRs were not confirmed. The practice of writing decision records spread at about the same time as LLMs, so few documents from before 2022-11-30 are expected. In Japanese, D-76 found only 10.

### Consequences

No threshold or rule changes. In the list of English set phrases (`corpus/phrases/en.toml`), the entries for `readme` and `design` came from corpora whose time was not confirmed. They are rebuilt in the collection of sentence frames.

## D-85 The list of set phrases becomes writing samples that carry a function, an example, and an effect

### Context

D-82 printed sentence endings and sentence openings from `brief`. The user reviewed them and found that they could not be used in that form. A string such as `を実行してください` ("run ...") shows what a document says and does not show how a sentence is built. The user asked for writing samples to draw on when drafting a sentence and when revising one. Each sample is to state what the wording does and what effect it is expected to have. Common set phrases are in scope as well.

### Decision

`brief` prints writing samples in place of the list of endings and openings. A sample has the fields below.

| Field | Content | Source |
|---|---|---|
| Function | The role the sentence plays | An explanation written by the authors |
| Sentence pattern or set phrase | A skeleton in which `〜` (`…` in English) replaces the specific words | The measured lists |
| Example | A sentence that uses the pattern | A sentence written for the sample |
| Effect | What the wording gives the reader | An explanation written by the authors |

A pattern or a phrase is used only when it is in a measured list. The measured lists are of two kinds.

- Sentence patterns (`corpus/frames/`) split a sentence into clauses and keep only the function words that end each clause. `research/phrases/frames_ja.py` extracts the Japanese ones and `research/phrases/frames_en.py` the English ones.
- Set phrases (`corpus/phrases/`) are the strings at the end and at the start of a sentence. The scripts of D-82 extract them.

Both lists no longer keep only the items that mark one document type. They record the share of owners for each document type.

Measurement decides which document types a sample is shown for. A sample can be shown for a document type only when its patterns and phrases were measured in the corpus of that type. Patterns and phrases used in four or more of the measured corpora are shown for every document type. No sample is shown for `notice`.

`brief` shows up to 12 samples, and `--detail detailed` shows all of them.

### Rationale

Counting only whole-sentence patterns left too few owners in the corpora with few authors, because a pattern splits into as many variants as there are combinations of clauses. The clauses that do not end a sentence (the links) and the last clause (the ending) are therefore counted separately. The table gives Japanese examples. Each value is the share of owners who use the pattern.

| Pattern | README | How-to | Design | Overview | Column | Teaching material |
|---|---|---|---|---|---|---|
| `〜すると、` (when ...) | 46% | 24% | 41% | 20% | 36% | 68% |
| `〜することで、` (by doing ...) | 23% | none | 36% | 9% | 21% | 68% |
| `〜するため、` (because ...) | 21% | none | 23% | 9% | 8% | 46% |
| `〜する場合は、` (if ...) | 16% | none | none | none | 6% | 46% |
| `〜するには、` (to ...) | 19% | none | none | none | 7% | 36% |

"none" means that fewer than five owners used the pattern. The numbers of owners are 43 for READMEs, 25 for how-to guides, 22 for design documents, 65 for overviews, 2,302 for columns, and 28 for teaching material.

D-82 kept only the phrases used at least 1.5 times as often as in the other document types. That condition removes a phrase such as `を参照してください` ("see ..."), which every document type uses. A widely used phrase serves better as a writing sample. The condition was therefore dropped.

The English lists were extracted again from corpora limited to content before 2022-11-30, following D-84. The period of the ADRs could not be confirmed, so English has no sample specific to `decision`. Japanese has none for `decision` either, because it has no corpus. Both are shown the common samples.

### Consequences

The section "Phrases common in this document type" of `brief --doctype <type>` becomes "Sentence patterns to draw on". The format of `crates/suikou-core/data/phrases.toml` changes.

The function and the effect are not results of measurement. Measurement confirms that people use a pattern, and it does not confirm the effect the pattern has on a reader. The tests confirm that every bundled pattern and phrase is in a measured list and that the example of a set phrase contains that phrase.

The extraction of patterns has limits. The Japanese extraction stands every verb in with `する`, and does not tell apart words whose forms coincide, such as the potential and the passive. The English extraction uses no morphological analysis and takes the skeleton from word lists, so an imperative is recognized only for the verbs on the list.

## D-86 Design documents found by their headings join the corpus, and the design samples grow

### Context

The user reviewed the writing samples of D-85 and pointed out that phrasing specific to design documents was missing. The cause was the corpus. The Japanese design corpus had 22 owners and was collected by path name, so it included diaries and release notes. The English design corpus consisted of Rust RFCs only.

### Decision

Design documents are searched for by their headings and added. The kinds `design_sections_ja` and `design_sections_en` of `research/corpus/fetch_pre_llm_ja.py` use GitHub code search to find headings such as "Goals", "Non-Goals", and "Alternatives", and their Japanese counterparts. Only a document with three or more design headings is fetched, at the content of a commit before 2022-11-30.

The added corpus was combined with the existing design documents, and the sentence patterns and idioms were measured again. Samples specific to design documents were added from the measured lists.

### Rationale

The fetch produced the following counts.

| Language | Documents fetched | Documents dropped for having no version before the cutoff | Owners in the measurement |
|---|---|---|---|
| Japanese | 29 | 4,139 | 22 to 32 |
| English | 250 | 1,743 | 87 to 235 |

The English fetch reached its cap of 250 documents. For Japanese, almost all candidates were written after the cutoff.

The table below shows patterns that many design-document owners use. Each value is the share of design-document owners who use the pattern.

| Language | Pattern or idiom | Design documents | Highest share in another document type |
|---|---|---|---|
| Japanese | 〜すること。 | 28% | 29% (tutorial) |
| Japanese | を行う | 27% | 29% (tutorial) |
| Japanese | 〜させる。 | 19% | 2% (column) |
| Japanese | 〜とする。 | 16% | 25% (tutorial) |
| English | … must …. | 20% | 5% (README) |
| English | This proposal | 17% | not measured |
| English | … could be …. | 15% | not measured |
| English | An alternative | 10% | not measured |

The samples available to a design document number 18 in Japanese and 32 in English.

### Consequences

The design shares in `corpus/frames/` and `corpus/phrases/` differ from the values recorded in D-85. The table in D-85 holds the values as of D-85.

The Japanese design corpus remains small. The 29 documents found by heading include documents that are not design documents, such as meeting records and blog posts. Only the file names were inspected, not the content. Translated documents are excluded from the measurement.

`Currently, …` is used by 21% of English design-document owners and `In the future, …` by 6%. Both are expressions that `maint/time-dependent` reports, so neither is bundled as a sample.

`brief` shows 12 samples by default, and a design document reaches that cap with its own samples alone. The common samples appear with `--detail detailed`.

## D-87 Specifications that organizations publish as PDF files join the design corpus

### Context

After D-86 the Japanese design corpus was still small and held almost no prose in the style of a specification. The user asked for typical headings and titles to be included in the writing samples, and named documents that industry bodies publish as PDF files as candidates.

### Decision

`research/corpus/fetch_spec_pdf_ja.py` fetches the PDF files listed on an organization's public pages and converts their headings and body text to Markdown. Headings come from the PDF bookmarks. Only documents whose PDF creation date precedes 2022-11-30 are kept, and only the last version of each document is kept.

A source qualifies only when it needs no application form or login and its `robots.txt` does not forbid the fetch.

| Organization | Verdict | Reason |
|---|---|---|
| ECHONET Consortium | Fetched | Publishes standards and specifications as PDF files |
| Digital Agency of Japan | Fetched | Publishes under the Public Data License (PDL1.0) |
| Information-technology Promotion Agency (IPA) | Fetched | Publishes the non-functional requirements grades as PDF files |
| SESSAME | Fetched | Publishes a requirements specification used for teaching |
| JASPAR | Not fetched | Each document requires a name, an affiliation, and consent to the terms |
| TOPPERS Project | Not fetched | Its `robots.txt` forbids AI crawlers by name |

The measurement counts each pair of organization and document series as one owner. Documents written to the same template, such as per-device specifications, form one series.

`research/phrases/headings.py` measures the forms of headings and titles and records them in `corpus/headings/`.

### Rationale

28 documents were adopted. 65 documents created after the cutoff and 7 with little Japanese body text were dropped. The owners grew by 15, so the design owners in the sentence-pattern measurement went from 32 to 47.

The table shows patterns and idioms that many design owners use after the addition and that few owners use elsewhere.

| Pattern or idiom | Design documents | Columns |
|---|---|---|
| 〜するが、 | 28% | 4% |
| 〜は、〜である。 | 21% | 1% |
| に示す | 21% | 0.3% |
| が考えられる | 21% | 0.3% |
| 〜とし、 | 17% | 0.6% |
| ものとする | 17% | 0.2% |
| 〜すべきである。 | 13% | 0.2% |

12 design samples were added from these patterns and idioms. The Japanese samples available to a design document number 30.

Among design headings, 26% of the owners use 「〜設計」 and 20% use 「はじめに」. Between 9% and 15% of the owners use 「〜仕様」, 「〜方針」, 「〜目的」, 「〜要件」, 「〜背景」, and 「〜概要」.

### Consequences

PyMuPDF reads the PDF files. It is not added to the repository's dependencies, and `uv` provides it only for the fetch.

The conversion from PDF has limits. Text inside figures and table cells enters the body as paragraphs. The sentence-pattern measurement counts only sentences that end with a full stop, which limits the effect, but the effect was not verified. A PDF without bookmarks has its short numbered lines treated as headings, so some headings are missed and some are wrong.

The unit of an owner is an author for the GitHub documents and a pair of organization and series for the documents added here. Because the units differ, the design shares cannot be compared strictly with the shares of other document types.

About 80 pages and 4 PDF files were fetched from the TOPPERS Project site during the survey, before its `robots.txt` was read. The PDF files were deleted and were not used in the measurement.

The forms of headings and titles are measured only and are not yet bundled as writing samples. T68 covers that work.

## D-88 Heading and title samples appear in a section apart from the sentence samples

### Context

The user asked for typical headings and titles to be part of the writing samples. D-87 measured the forms of headings and titles into `corpus/headings/`.

### Decision

`brief --doctype <type>` prints a section named "Headings to draw on" after the sentence patterns. A sample holds what the section under the heading contains, and the form of the heading. A sample that rests on a measured form only carries a heading with that form. For example, `Verify …` carries "Verify the installation". A heading sample has no statement of effect.

Three kinds of form are measured.

- An exact form is a heading that many documents write as the same string, such as "Prerequisites".
- A tail form is a heading that shares its last words, such as "… overview". In Japanese it shares its last two to seven characters.
- A head form is a heading that shares its first words, such as "How to …".

The document types that receive a sample are decided as in D-85. The cap on heading samples is 12 and is counted apart from the cap on sentence samples.

### Rationale

Headings serve a different purpose from sentence samples. A writer consults a sentence sample while writing one sentence, and a heading sample while deciding the structure of the document. In a single list, the headings would fill the cap of 12, and the sentence samples would no longer be printed.

The table shows examples from the measurement. Each value is the share of owners who use the form.

| Document type | Language | Common headings |
|---|---|---|
| How-to guide | Japanese | 「手順」 58%, 「前提条件」 38%, 「事前準備」 38% |
| README | Japanese | 「〜方法」 56%, 「概要」 36%, 「ライセンス」 36%, 「インストール」 31% |
| Design document | Japanese | 「〜設計」 26%, 「はじめに」 20%, 「〜方針」 13%, 「〜目的」 13% |
| How-to guide | English | "Prerequisites" 48%, "Before you begin" 41%, "Steps" 35% |
| Design document | English | "Motivation" 83%, "Drawbacks" 53%, "Goals" 20%, "Non-goals" 14% |

The bundled heading samples number 34 in Japanese and 32 in English.

### Consequences

The English design headings lean toward the Rust RFC template. "Motivation" and "Drawbacks" score high because RFCs make up a third of the design owners.

Few title forms were collected, because the content of a title differs from one document to the next. The bundled title samples are three for Japanese columns and two for English. 6% of the Japanese columns use 「〜まとめ」 in the title, but `register/rare-wago` reports it when the heading 「まとめ」 appears in the same document, so it is not bundled.

A tail form is cut by character count, so forms cut in the middle of a word, such as 「〜込み」, remain in the list. A person selects the bundled samples, and no such form is bundled.

The `structure` rules define the required sections of each document type. The heading samples do not change the required sections.

## D-89 MATTR is not judged below its window, and an empty document has no metrics

### Context

A review of the CLI in v0.7.0 found a `mattr100` finding on a document whose body was a single sentence. An empty file received a warning for `en.prose_ratio`.

`mattr100` is the mean type-token ratio over windows of 100 tokens. For a document with fewer than 100 tokens, the code returned the type-token ratio of the whole document in its place. That value cannot be compared with a mean over windows, and it rises as the document shortens.

### Decision

`measure` omits `mattr100` for a document with fewer tokens than the window. For a document with an empty body, it omits every metric. A metric that is omitted is not compared with its threshold.

The lower bound is the window size itself and does not come from a measurement. No lower bound is added to `kango_ratio` or `prose_ratio` for short documents that have a body, because no measurement exists to set one.

### Consequences

The thresholds in the bundled profiles do not change. A README of fewer than 100 words no longer receives the `en.mattr100` finding. The samples that `baseline` calibrates from also lose the `mattr100` of documents below the window.

The same review fixed the defects below.

- `plot` writes the plot inside `.suikou/plans/` even for a path that contains `..`.
- The `doctype:` field of the front matter is read from a document with CRLF line endings.
- The `check` tool of the MCP server reads the `doctype:` field when the body arrives as `text`.
- The `doctype` argument of the `brief` tool of the MCP server offers every document type.
- `plot` and `doctype` validate the value of `--lang`.
- `check` validates the value of `--format` before it reads a file.

## D-90 Tokenization is not repeated, and files are checked in parallel

### Context

The user asked for `check` to run faster and without wasted memory, and accepted memory that buys speed.

A measurement of `check` in v0.7.0 showed that morphological analysis took about 60% of the run time on Japanese documents. For the decision record of 330,000 bytes, the tool analyzed 560,000 bytes for a body of 110,000 bytes. On English documents, the MATTR computation took most of the run time, because it counted the words of the window again for every step of the window.

### Decision

The changes below were adopted. None of them changes the output. The JSON before and after the changes is identical for a Japanese corpus of 2,159 documents and for the documents of this repository.

| Change | What it does |
|---|---|
| Reuse of the analysis of each segment | lindera cuts its input after `。`, `、`, a newline or a tab, and analyzes each segment independently. The analysis is kept for each segment string, so a segment that appears in the body, the prose, a block and a sentence is analyzed once |
| Reuse of features | The part of speech, the conjugation form, the word origin and the lemma are read once for each dictionary word and kept. `Token` holds them as `&'static str` |
| MATTR | Only the word that enters the window and the word that leaves it are counted |
| Block analysis | `register/rare-wago` and `register/prefer-katakana` analyze each block once between them |
| Regular expressions | The rules for the lead and for work notes compile their expressions once |
| Parallel checks | Several files are checked on as many threads as the machine has CPUs. Each thread loads the dictionary once |
| Reports | A thread converts a report to its output form and drops it at once. With `--quiet`, no output is built |
| Link-time optimization | The release build sets `lto = "fat"` and `codegen-units = 1`. The build grows from 6 s to 45 s |

The table shows the measurements, taken on a machine with 20 cores as the shortest of seven runs.

| Target | Before | After |
|---|---|---|
| Japanese corpus, 2,159 documents (42 MB) | 42.6 s, 218 MB | 1.7 s, 496 MB |
| The same corpus on one core | not measured | 13.7 s, 206 MB |
| Nine documents in `docs/content/ja` | 424 ms, 154 MB | 67 ms, 143 MB |
| One Japanese decision record (330,000 bytes) | 188 ms, 150 MB | 63 ms, 109 MB |
| Nine documents in `docs/content/en` | 96 ms | 14 ms |
| One English decision record | 48 ms | 18 ms |

The analysis of each segment is kept in a table for each thread. Of the bytes submitted for analysis, the table held 63% for the README, 73% for the decision record, and 66% for the corpus. The table is emptied when the segments it holds exceed 256 KB. With a limit of 8 MB, peak memory for the corpus reached 1.28 GB. The same segment seldom appears in two documents, so a large limit adds no speed.

The reuse of features is a table for each thread, keyed by the number of the dictionary word. A word was found in the table in 89.6% of lookups for the README, 98.2% for the decision record, and 99.1% for the corpus on 20 threads.

### Alternatives not adopted

| Alternative | Reason |
|---|---|
| Concatenate the analyses of the blocks into the analysis of the body | The last segment of a block carries a newline inside the body. The analysis can differ with and without the newline. The segment table treats the two as different segments |
| Store check results on disk for each file content | Nine documents take 94 ms, so the benefit is small against the invalidation that profiles, settings and versions would require |
| Share the feature table between threads | Every lookup would need a lock. A table for each thread already finds 99.1% |

### Consequences

Peak memory rises when many files are checked in parallel. The increase is the analyzer and the two tables of each thread. The user accepted memory that buys speed. For one file or a few files, peak memory is lower than before.

The feature fields of `Token` changed from `String` to `&'static str`. The strings stay allocated until the process exits. The dictionary vocabulary bounds their amount.

The same work fixed the defects below.

- The path table of `.suikou/structure.toml` matches whole directory names. `docs/ja` does not match `docs/japanese/`. A document passed as an absolute path also matches.
- A `doctype:` field with an empty value declares no document type.
- `hook` decides the document type by the same steps as `check`.
- `review` stores the first comment after a record moved to `done/` under the same number as its response.

## D-91 A Claude Code plugin and `install.sh` are the two ways to install

### Context

In v0.7.0 installation took three separate procedures. The binary came from `install.sh`. The skills were copied from `skills/` after fetching the repository. The hook was registered by hand, by appending the JSON that `suikou hook config` prints to `settings.json`. The more procedures a README shows, the more users stop partway through.

What users expect is one command that installs everything, the CLI included. `npx skills add KazuyoshiAkiyama/suikou` recognizes the `skills/<name>/SKILL.md` layout as it is, but it only copies files. It installs no binary and registers no hook.

### Decision

The README shows two ways. With Claude Code, suikou is installed as a plugin. Outside Claude Code, `install.sh` installs the `suikou` command.

The repository root is defined as both a plugin and a marketplace. `.claude-plugin/plugin.json` and `.claude-plugin/marketplace.json` are added, and the skills are used from `skills/` as they are. The hook is defined in `hooks/hooks.json`, and the MCP server in `mcpServers` of `plugin.json`.

`bin/suikou` is a shell script that the plugin adds to PATH. When `~/.local/bin/suikou` is missing it runs `install.sh`, and then it passes its arguments to the binary. A session-start hook runs the script in the background, so the download finishes before the first use.

`suikou setup` stays as the way for users who do not use the plugin. The command places the skills bundled in the binary in `~/.claude/skills/` and registers the hook in `settings.json`. `install.sh` does not run it, because the hook would run twice alongside the plugin.

Paths that assumed the layout of this repository were removed from the skill text. The `suikou` skill opens with a step in which the agent runs `install.sh` when the command is missing. That step serves an environment where only the skills were added with `npx skills add`.

### Rationale

A plugin is the standard Claude Code mechanism that adds skills, hooks, MCP servers and executables with one command. `claude plugin install suikou --marketplace KazuyoshiAkiyama/suikou` adds the marketplace and installs the plugin in one step.

Distributing the binary as an npm package was not adopted. suikou is not an npm package, and users would see no reason for npm to be the distribution channel. Putting the MCP server definition in `.mcp.json` at the repository root was not adopted either. A Claude Code session that opens the repository reads that file as project configuration and cannot resolve the plugin variables.

### Consequences

Keeping the key order of `settings.json` required the `preserve_order` feature of `serde_json`. As a result, the key order in the output of `check --format json` changed from alphabetical order to the order of the struct definitions. The values are unchanged. On the 2,159 files of `corpus/cache/qiita_ja`, the output before and after the change was confirmed equal as JSON values.

The plugin copies the whole repository. The binary version is the published release that `install.sh` fetches, and it can differ from the version of the skills. `bin/suikou` does not work on Windows.

## D-92 A table of casual native verbs goes into the `ja-style` skill, and the README example is generated without context

### Context

The Before and After shown at the top of the README were generated in a separate session that had no skills and no settings. `claude -p` was run in an empty directory with skills disabled, no settings sources, no tools, and a replaced system prompt. The subject matter is the facts in `research/exercise/tsubame.md`.

A short README drew almost no findings. The Sonnet output had one, and the Haiku output had none. For a design document, the Sonnet output had 47 findings and the Haiku output had 44. The English design document had 21.

The After was produced by a separate session that had only the skills and the hook, placed with `suikou setup --project`, and that revised the same document. The Japanese document went from 47 findings to none, and the English one from 21 to 2. The counts are under the built-in profile.

The revised Japanese document still contained casual native verbs such as `選ぶ` and `送る`. `register/rare-wago` detects only words that are nearly absent from the reference corpus. These verbs appear in the reference corpus, so they are not detected.

### Decision

A table that maps native verbs to Sino-Japanese verbs goes into the `ja-style` skill. It covers `選ぶ`, `送る`, `変える`, `直す`, `消す`, `作る`, `決める` and `使う`. It does not become a `check` rule.

The README shows a passage of the design document generated by the procedure above as Before and After. The full texts and the prompts are in `examples/before-after/`, and a test confirms that the README excerpts match the full texts.

### Rationale

The table rests on the measurement in `research/lexshift/wago_verbs.py`.

| Native verb | Sino-Japanese verb | Human documents (798): native and Sino-Japanese | AI documents (150): native and Sino-Japanese |
|---|---|---|---|
| `選ぶ` | `選択する` | 80 and 559 | 424 and 15 |
| `送る` | `送信する` | 59 and 212 | 262 and 18 |
| `変える` | `変更する` | 59 and 986 | 337 and 96 |
| `直す` | `修正する` | 7 and 206 | 382 and 12 |
| `消す` | `削除する` | 38 and 606 | 337 and 119 |
| `作る` | `作成する` | 190 and 1,469 | 633 and 61 |
| `決める` | `決定する` | 49 and 177 | 187 and 5 |
| `使う` | `使用する`, `利用する` | 1,729 and 5,834 | 1,164 and 55 |

It is not a `check` rule because the meaning of these verbs changes with context. `使う` appears 1,729 times in the human documents. Reporting every occurrence would fire on human documents.

### Consequences

The documents and the skill text of this repository use the native verbs of the table in places. They have not been rewritten. The effect of the table has not been confirmed in the exercise.

### Further measurement

Candidates came from `research/lexshift/colloquial_ja.py` and `research/lexshift/colloquial_en.py`. The scripts print words that the AI documents use at a far higher rate than the human documents and that at least 20% of the AI owners use. The candidates were then measured as pairs in `wago_verbs.py` and `plain_verbs_en.py`.

A pair goes into the table when it meets either of two conditions. The first is that the human documents use the formal word in at least 75% of the cases and the AI documents in at most 50%. The second is that the plain word appears in the AI documents at least four times as often as in the human documents. The second condition was added by the user's decision to judge strictly. Under it, verbs that human documents also use often in the native form, such as `待つ` and `戻す`, are adopted. The rate is per 100,000 characters for Japanese and per 100,000 words for English.

| Native verb | Sino-Japanese verb | Human: plain and formal | AI: plain and formal | Rate ratio (AI / human) | Verdict |
|---|---|---|---|---|---|
| `選ぶ` | `選択する` | 80 and 559 | 424 and 15 | 18.9x | adopted |
| `送る` | `送信する` | 59 and 212 | 262 and 18 | 16.3x | adopted |
| `変える` | `変更する` | 59 and 986 | 337 and 96 | 21.0x | adopted |
| `直す` | `修正する` | 7 and 206 | 382 and 12 | 178.5x | adopted |
| `消す` | `削除する` | 38 and 606 | 337 and 119 | 31.5x | adopted |
| `作る` | `作成する` | 190 and 1,469 | 633 and 61 | 12.1x | adopted |
| `決める` | `決定する` | 49 and 177 | 187 and 5 | 13.5x | adopted |
| `使う` | `使用する`, `利用する` | 1,729 and 5,834 | 1,164 and 55 | 2.4x | adopted |
| `確かめる` | `確認する` | 65 and 715 | 530 and 329 | 29.1x | adopted |
| `足す` | `追加する` | 57 and 1,003 | 226 and 207 | 14.1x | adopted |
| `残す` | `保持する` | 45 and 425 | 253 and 44 | 19.7x | adopted |
| `止める` | `停止する` | 22 and 184 | 133 and 14 | 20.7x | adopted |
| `止まる` | `停止する` | 6 and 184 | 63 and 14 | 29.5x | adopted |
| `分ける` | `分割する` | 30 and 84 | 109 and 11 | 12.7x | adopted |
| `比べる` | `比較する` | 24 and 107 | 111 and 31 | 17.3x | adopted |
| `揃える` | `統一する` | 3 and 9 | 139 and 6 | 130.0x | adopted |
| `要る` | `必要` | 1 and 3,429 | 93 and 210 | none in human | adopted |
| `数える` | `集計する`, `カウントする` | 16 and 27 | 85 and 17 | 19.8x | adopted |
| `作り直す` | `再作成する` | 1 and 55 | 86 and 1 | none in human | adopted |
| `動かす` | `実行する` | 35 and 1,526 | 93 and 220 | 9.7x | adopted |
| `移す` | `移動する` | 42 and 467 | 93 and 30 | 7.9x | adopted |
| `待つ` | `待機する` | 81 and 37 | 210 and 2 | 9.3x | adopted |
| `保つ` | `維持する` | 67 and 80 | 89 and 16 | 4.9x | adopted |
| `描く` | `描画する` | 4 and 28 | 103 and 51 | 96.0x | adopted |
| `戻す` | `復元する` | 68 and 6 | 410 and 29 | 22.5x | adopted |
| `違う` | `異なる` | 248 and 864 | 237 and 22 | 3.5x | adopted |
| `変わる` | `変化する` | 118 and 124 | 305 and 7 | 9.5x | adopted |
| `入れる` | `追加する`, `挿入する` | 190 and 1,074 | 326 and 218 | 6.2x | adopted |
| `出す` | `出力する` | 1,482 and 239 | 710 and 33 | 1.7x | rejected |
| `纏める` | `集約する`, `統合する` | 111 and 91 | 196 and 25 | 6.3x | adopted |
| `出る` | `出力される`, `表示される` | 107 and 628 | 616 and 74 | 20.5x | adopted |
| `合わせる` | `一致させる`, `調整する` | 169 and 112 | 140 and 14 | 3.0x | rejected |
| `外す` | `除外する`, `解除する` | 136 and 64 | 155 and 43 | 4.1x | adopted |
| `届く` | `到達する` | 11 and 43 | 73 and 5 | 22.7x | adopted |
| `落ちる` | `失敗する`, `異常終了する` | 4 and 243 | 32 and 146 | 30.0x | adopted |
| `引き継ぐ` | `継承する` | 7 and 62 | 113 and 1 | 52.5x | adopted |
| `差し替える` | `置換する` | 0 and 10 | 74 and 5 | none in human | adopted |
| `壊れる` | `破損する` | 27 and 1 | 37 and 0 | 5.0x | adopted |
| `使い回す` | `再利用する` | 0 and 76 | 23 and 8 | none in human | adopted |
| `組み立てる` | `構築する` | 5 and 153 | 41 and 11 | 38.0x | adopted |
| `起きる` | `発生する` | 61 and 412 | 46 and 8 | 2.7x | adopted |
| `回す` | `実行する` | 16 and 1,526 | 73 and 220 | 17.0x | adopted |
| `消える` | `削除される` | 30 and 243 | 80 and 16 | 9.4x | adopted |
| `進める` | `実施する` | 25 and 20 | 62 and 10 | 9.7x | adopted |

The English results are as follows.

| Plain word | Formal word | Human: plain and formal | AI: plain and formal | Rate ratio (AI / human) | Verdict |
|---|---|---|---|---|---|
| `keeps` | `retains`, `maintains`, `preserves` | 134 and 144 | 1,024 and 79 | 7.7x | adopted |
| `holds` | `contains`, `stores` | 60 and 586 | 584 and 312 | 9.8x | adopted |
| `carries` | `contains`, `includes` | 36 and 1,179 | 378 and 216 | 10.6x | adopted |
| `lives in` | `is located`, `resides`, `is stored` | 6 and 74 | 114 and 10 | 19.4x | adopted |
| `picks` | `selects`, `chooses` | 41 and 651 | 200 and 278 | 4.9x | adopted |
| `says` | `states`, `specifies`, `indicates` | 42 and 1,388 | 529 and 97 | 12.7x | adopted |
| `shows` | `displays` | 232 and 211 | 975 and 68 | 4.2x | adopted |
| `gives` | `provides` | 307 and 1,183 | 271 and 27 | 0.9x | adopted |
| `stays` | `remains` | 33 and 114 | 510 and 55 | 15.5x | adopted |
| `asks` | `prompts`, `requests` | 42 and 1,757 | 397 and 818 | 9.5x | adopted |
| `refuses` | `rejects` | 6 and 125 | 552 and 139 | 94.2x | adopted |
| `ends` | `terminates`, `completes` | 18 and 346 | 132 and 153 | 7.3x | adopted |
| `comes from` | `is derived from`, `originates` | 34 and 21 | 135 and 23 | 4.0x | rejected |
| `by hand` | `manually` | 3 and 107 | 66 and 11 | 22.6x | adopted |
| `the whole` | `the entire` | 20 and 95 | 162 and 5 | 8.1x | adopted |
| `with no` | `without` | 53 and 399 | 242 and 624 | 4.6x | adopted |
| `so (clause)` | `therefore`, `as a result`, `thus` | 130 and 181 | 705 and 38 | 5.4x | adopted |
| `gets` | `receives`, `obtains`, `retrieves` | 336 and 253 | 368 and 59 | 1.1x | rejected |
| `needs` | `requires` | 902 and 790 | 521 and 256 | 0.6x | rejected |
| `lets` | `allows`, `enables` | 175 and 1,562 | 113 and 203 | 0.6x | rejected |
| `checks` | `verifies`, `validates` | 580 and 206 | 1,008 and 236 | 1.7x | rejected |
| `makes sure` | `ensures` | 173 and 453 | 5 and 5 | 0.0x | rejected |
| `fixes` | `resolves`, `corrects` | 67 and 155 | 279 and 209 | 4.2x | adopted |
| `starts` | `begins`, `initiates`, `launches` | 432 and 113 | 716 and 219 | 1.7x | rejected |

### Guidance that does not rest on measurement

The preference for a noun followed by `後` (`リネーム後も`) went into the `ja-style` skill by the user's decision. The measurement favors neither form. For that reason it is a weak preference, limited to cases where both forms carry the meaning.

Guidance against a noun that has lost its modifier went into the `ja-style`, `en-style` and `suikou` skills. The session that revised the README example changed `切り替えの方式は2つある` into `方式は、〜がある`. `register/rare-wago` reported `切り替え`, and the agent deleted the word in place of replacing it. This guidance is a step that keeps a revision from losing information, and it does not rest on a measurement of style.

## D-93 Writing moves to the `suikou-writer` subagent, and the scope of the rules is revised

### Context

The README example was first written inside the conversation, and it turned out exaggerated in a way that real AI output is not. The words and the style used in a conversation carry over into the document written there. The text of the skills and of `brief` decides how suikou behaves, so this effect would reach the style of users' documents.

In the same period, `register/rare-wago` reported the noun `切り替え`, and the session that revised the document deleted the word together with the modifier. The problem each rule solves was therefore reviewed, and the fire rate of each rule was measured on human and AI documents.

### Decision

The subagent definition is `agents/suikou-writer.md`. The plugin provides it as `suikou:suikou-writer`, and `suikou setup` places it in `~/.claude/agents/`. This repository links it from `.claude/agents/` and delegates the writing of documents and skill text to it. The definition sets `omitClaudeMd`, so the project CLAUDE.md is not loaded either.

`register/rare-wago` is limited to verbs, adjectives, adjectival nouns and adverbs. Nouns are out of scope.

`新しい` and `既存の` are removed from the Japanese word list of `maint/time-dependent`.

### Rationale

**Effect of the agent definition.** Sonnet with no context wrote a design document on one subject three times under each condition. The table verbs were counted with `research/exercise/verb_share.py`.

| Condition | Share of native verbs | Findings |
|---|---|---|
| No guidance | 57% to 65% | 24 to 35 |
| Agent definition | 0% to 6% | 8 to 11 |
| Agent definition and the output of `brief` | 6% to 9% | 7 to 13 |
| Agent definition and excerpts of human documents | 0% to 3% | 7 to 12 |
| Excerpts of human documents alone | 48% to 57% | 8 to 12 |

Reading human documents first cut the findings to a third of the unguided count. It barely changed the choice of verbs. What changed the verbs was the definition with the table spelled out. The definition therefore carries the table, and reading human documents first is a step it runs when such documents exist.

This agrees with what the literature reports. The section "What the literature reports" gives the content.

**Scope of `register/rare-wago`.** The problem this rule solves is an action written with a native verb where a Sino-Japanese verb belongs (D-27, D-37). The fire rates before and after the change are as follows.

| | Human (798) | AI (150) |
|---|---|---|
| Before | 21.6% | 68.0% |
| After | 11.8% | 50.7% |

Before the change, the words most often reported in human documents were `角` (43 documents) and `波` (11), which are nouns of the subject matter. In AI documents `枠`, `切り替え`, `手元` and `日` were reported as well. After the change, the words most often reported in AI documents are `確かめる`, `足す`, `直す`, `出る` and `変える`.

**Word list of `maint/time-dependent`.** `新しい` was reported in 36% of the human documents and `既存の` in 15%. These words mostly mark the state before or after an operation, as in `新しいファイルへ書き始める`, and do not depend on the day of writing. The English list leaves out `new` and `existing` because they cause many false positives. The Japanese list now matches it.

### Rules reviewed

The table gives the share of documents with a finding of warning or above, per rule.

| Rule | Human (Japanese) | AI (Japanese) | Verdict |
|---|---|---|---|
| `ja.prose_ratio` | 25.6% | 84.7% | unchanged |
| `maint/time-dependent` | 59.1% | 74.7% | words removed |
| `ja.list_ratio` | 33.6% | 66.7% | unchanged |
| `maint/parallel-items` | 44.4% | 62.0% | severity changed to info (D-94) |
| `glossary/variant` | 23.4% | 51.3% | unchanged |
| `register/rare-wago` | 11.8% | 50.7% | scope limited |
| `register/prefer-katakana` | 12.7% | 40.0% | unchanged |
| `ja.demonstrative_per_1k` | 5.8% | 39.3% | unchanged |
| `ja.mattr100` | 1.3% | 34.0% | unchanged |
| `maint/numbered-heading` | 0.6% | 17.3% | unchanged |
| `maint/list-lead-in` | 21.8% | 9.3% | severity changed to info (D-94) |

`maint/parallel-items` and `maint/list-lead-in` fire on more than 20% of the human documents. In English, `maint/parallel-items` fires on 51.8% of the human documents and 43.5% of the AI documents, and `maint/list-lead-in` on 44.8% and 42.0%. These rules rest on style guide conventions and do not separate AI documents.

`ja.list_ratio` and `ja.prose_ratio` fired on an example a few lines long. In the human documents, however, none of the 31 documents under 300 characters fires. No basis for a lower bound was found.

### What the literature reports

The following was confirmed in the body of each paper. Only the appendix figures of Pucci et al. were confirmed from a summary.

**Text in the context changes the words and the syntax of the text that follows.** Jumelet et al. measured, on 15,000 pairs of dative sentences, how far a prime raises the log likelihood of a sentence with the same structure. The factor that predicted the effect best was lexical overlap between prime and target. The coefficient of verb overlap was 1.491 and 1.535. Semantic similarity of the sentences did not predict the effect.

Pucci et al. confirmed the same effect in generated text. When the prime and the target were coherent in topic, the lexical overlap between the generated sentence and the prime (Jaccard) rose from 0.12 to 0.24. The context of D-93, that the words of a conversation carry over into the document, agrees with this result.

**A less expected structure primes more.** Zhou et al. confirmed, in Llama-2 13b and GPT-3, that a prime with a rarer structure has a larger effect. GPT-2 did not show it.

Jumelet et al. also report that the surprisal of the prime predicts the effect. Larger models tend to show the effect more clearly, a point that Jumelet et al. call tentative.

**Showing examples transfers a style only in part.** Wang et al. had models write after seeing five texts by one author, and judged the output with authorship classifiers. The rate at which the right author was among the top five rose from 28.62 to 59.65 for GPT-4o on Enron email, and from 17.22 to 39.39 on blogs. Changing the number of examples from 2 to 10 changed the result very little. Choosing examples on the same topic lowered attribution accuracy from 69.33 to 36.00.

**Examples alone are copied.** Yang and Carpuat compared passing the examples as they are with first having the model describe the register of the examples. With the examples alone, the lexical overlap between output and examples (Rouge-1) was 0.864. With the described register it was 0.251. A feature list written by a person, passed alone, is not tested in that paper.

From these results the agent definition takes the following policy. It writes without the conversation context. It states the choice of verbs in a table, not through examples. It limits the reading of human documents to a reference for structure and tells the agent not to copy their wording. It reads two or three documents.

**Delegating to a subagent.** The Anthropic posts recommend that a delegation carry an objective, an output format, the tools and sources to use, and the task boundaries. A subagent works in its own context and returns only a summary, typically of 1,000 to 2,000 tokens. Examples should be few, diverse and canonical, not a list of edge cases. The section on writing with a subagent in CLAUDE.md follows this and fixes what a request contains.

### References

- Pucci, Li, Sinclair. [Patterns of Priming in Production: Lexical, Semantic and Structural Alignment in Language Model Generation](https://aclanthology.org/2026.findings-emnlp.1795/). Findings of EMNLP 2026.
- Jumelet, Zuidema, Sinclair. [Do Language Models Exhibit Human-like Structural Priming Effects?](https://arxiv.org/abs/2406.04847). 2024.
- Zhou, Frank, McCoy. [Is In-Context Learning a Type of Error-Driven Learning? Evidence from the Inverse Frequency Effect in Structural Priming](https://arxiv.org/abs/2406.18501). 2024.
- [Catch Me If You Can? Not Yet: LLMs Still Struggle to Imitate the Implicit Writing Styles of Everyday Authors](https://arxiv.org/abs/2509.14543). 2025.
- [Steering Large Language Models with Register Analysis for Arbitrary Style Transfer](https://arxiv.org/abs/2505.00679). 2025.
- Anthropic. [Create custom subagents](https://code.claude.com/docs/en/sub-agents). 2026.
- Anthropic. [Effective context engineering for AI agents](https://www.anthropic.com/engineering/effective-context-engineering-for-ai-agents). 2025.

## D-94 The list rules drop to info, and the share of native verbs becomes a document metric

### Context

The review in D-93 found that `maint/list-lead-in` and `maint/parallel-items` fire on human documents about as often as on AI documents. The same review found that the share of native verbs among the table verbs separates product documentation from AI documents.

### Decision

The severity of `maint/list-lead-in` and `maint/parallel-items` changes from error to info.

The document metric `ja.wago_verb_ratio` is added. It is the count of native verbs of the table divided by the count of native and Sino-Japanese verbs of the table. Only documents with at least 20 table verbs are judged. The threshold is 0.5, the direction is above, and the severity is info. It does not apply to the `column` type.

### Rationale

**List rules.** `suikou check --fail-on warning` fails on a single finding of warning or above. At warning, the writing agent would still be forced to fix them. Nothing supports making a rule that fires on 20% to 50% of human documents a pass condition, so the level is info. The basis in style guides is unchanged, so the findings are still reported.

**Share of native verbs.** The value per document was measured with the Rust implementation.

| Corpus | Documents judged | Median | 90th percentile | Documents above 0.5 |
|---|---|---|---|---|
| `pro_ja` (product documentation) | 312 | 0.14 | 0.36 | 3.5% |
| `howto_ja` | 94 | 0.12 | 0.64 | 16.0% |
| `readmes_ja` | 56 | 0.35 | 0.74 | 32.1% |
| `zenn_ja` | 296 | 0.43 | 0.75 | 40.2% |
| `native_ja` | 129 | 0.48 | 0.71 | 44.2% |
| `qiita_ja` | 1,377 | 0.58 | 0.84 | 60.1% |
| `ai_columns_ja` | 41 | 0.69 | 0.93 | 75.6% |
| `ai_docs_ja` | 63 | 0.83 | 0.96 | 85.7% |

The metric separates product documentation from AI documents clearly. In articles and READMEs written by people, however, 32% to 60% of the documents exceed 0.5. A high share of native verbs is not specific to AI documents. It marks a register closer to speech than product documentation. The severity is therefore info. Because more than half of `qiita_ja` fires, the metric does not apply to the `column` type.

The figures in D-93, 3.3% for humans and 79.6% for AI, came from a regular-expression count in which the human side was `pro_ja` alone. The table in this decision is the measurement with the implementation.

### Consequences

The verb table in the `ja-style` skill stays as guidance toward the register of product documentation. It cannot serve as evidence that a document was written by AI.

A Sino-Japanese verb is counted where a noun is followed by a verb of the `する` family. `必要` is not a verb, so the pair of `要る` is not counted. `出す` and `合わせる` were rejected in D-92 and are not counted.

## D-95 The review of the sample documents changes the default headings and the skill guidance

### Context

The user reviewed sample documents written by `suikou-writer` and recorded ten comments. The comments fell into heading names, word choice and the way a sequence is written.

### Decision

The headings that `suikou plot` and `suikou brief` propose in Japanese change. The motivation section of a design document or a proposal, and the context section of a decision record, default to `背景`. The consequences section of a decision record defaults to `結論`. The earlier headings are still recognised as the same sections. The guidance of the consequences section says `利点と欠点`.

The guidance of `ja.list_ratio`, `ja.prose_ratio` and `en.prose_ratio` now says to keep sequential steps and phases as a numbered list.

The `ja-style` skill, the `en-style` skill and the agent definition gain the following guidance.

- The route that data or processing takes is written `経路`, and `パス` is limited to files and URLs.
- A sequence of three or more steps, phases or stages is a numbered list. It is not joined with arrows and not packed into one sentence.
- Words that refer to one thing take one notation across the document, whether the difference is katakana against English, a long vowel mark, or okurigana.
- A sentence that announces the topic of a section or a document prefers `〜について説明する`.

### Rationale

The headings were counted in 123 decision records written in Japanese by people.

| Section | Headings and the number of documents using them |
|---|---|
| Context | `背景` 33, `コンテキスト` 21, `文脈` 6, `コンテクスト` 0 |
| Consequences | `結果` 24, `影響` 23, `結論` 6, `帰結` 5 |

`結果` and `影響` are four times as frequent as `結論` in the count. The user saw this count and chose `結論` as the default. `結果` and `影響` are recognised as the same section.

The words for advantages and drawbacks were counted in product documentation: `利点` 57, `欠点` 24, `長所` 7, `短所` 6, `良い面` 1, `悪い面` 0. The user proposed `長所` and `短所`. Following the count, the tool's guidance says `利点と欠点`, and the skill accepts both pairs.

The guidance on numbered lists rests on the Google developer documentation style guide. The metric guidance said only to move bullet lists back into prose, and the agent had packed a list of phases into one sentence.

`〜について説明する` and `〜を説明する` occur 101 and 130 times in product documentation and 25 and 23 times in native documents, so both are in use. This guidance is a preference decided by the user, not a rule. The use of `経路` is likewise guidance decided by the user.

### A rule for mixed notation

The rule `maint/inconsistent-notation` is added. It reports a noun written in two notations within one document, at the positions of the rarer notation. The severity is warning. It covers katakana nouns that differ only by a final long vowel mark (`サーバ` and `サーバー`) and nouns that differ only by okurigana (`割当` and `割り当て`).

Consistent notation is a convention of the JTF Japanese style guide for translation. The fire rate per document is as follows.

| Corpus | Documents | Fire rate |
|---|---|---|
| `pro_ja` | 798 | 4.6% |
| `ai_docs_ja` | 150 | 8.0% |
| `zenn_ja` | 702 | 9.4% |
| `native_ja` | 223 | 16.6% |

The first implementation compared the forms with every long vowel mark removed and with every hiragana removed. It reported `パス` and `パース`, `置換` and `置き換え`, and `入れ替え` and `入れ替わり` as one word. The rule therefore removes only a final long vowel mark, and for nouns with kanji it requires the same word origin and that one form be the other with characters removed.

A difference between kanji and hiragana (`時` and `とき`) is not reported. Both occur in 142 documents of `pro_ja`, and a convention separates them by use. A mix of katakana and English (`ホットストア` and `hot store`) is not reported either. A katakana word and its English source both occur in 52.7% of `pro_ja` and 54.7% of `ai_docs_ja`, and the rule cannot tell this from English written as a product name or a label on screen. The skill guidance handles this mix. The rule is not ported to the textlint preset.

### References

- Google. [Lists](https://developers.google.com/style/lists). Google developer documentation style guide.
- Japan Translation Federation. [JTF 日本語標準スタイルガイド（翻訳用）](https://www.jtf.jp/tips/styleguide). Version 4.0, 2026.

## D-96 An `update` subcommand is added, and kanji nouns that only generated documents use enter the glossary

### Context

A user who had installed `suikou` had to fetch and run `install.sh` again for every release. The launcher that the Claude Code plugin installs runs the installer only when `suikou` is missing, so an installed binary stayed at its old version.

The user also pointed out that generated documents overuse short kanji nouns such as `正本`. A word of this kind compresses a meaning into one word, where human documents describe it, as in 「唯一の参照元」, 「正規の〜」 and 「〜を正とする」. The user asked for a norm that rests on measurement.

### Decision

`suikou update` is added. The subcommand runs the `install.sh` bundled in the binary, with the directory of the running `suikou` as the destination. `install.sh` gains `--only-newer-than <version>` and installs only when the release has a higher version number than that version. `suikou update --version <tag>` installs the given release whether its version number is higher or lower. After the binary is replaced, the subcommand runs `suikou setup` with the installed binary when the skills are present in `.claude` under the home directory. On Windows the subcommand exits with an error.

The `[[term]]` section of the glossary gains `正本`, `撤去`, `改名` and `新設`. `glossary/variant` suggests `唯一の参照元`, `削除`, `リネーム` and `追加` for them. `新設` inside `最新設定` is not reported.

### Rationale

`update` does not implement an HTTP client, archive extraction or checksum calculation in Rust. `install.sh` already implements them, and the checksum verification and the `selftest` run follow the same procedure. Versions are compared as numbers, component by component from the left. A string comparison would judge `0.9.0` higher than `0.10.0`.

Skills in `.claude` under the working directory are not updated. In a repository that edits the skill sources in the working directory, as this repository does, overwriting them with the release would discard the edits.

The nouns were selected by the number of owners. Because nouns depend on the subject matter, the comparison uses the share of owners who use a noun, not its number of occurrences. The targets are common nouns of two or more characters whose surface form is kanji only. The human documents are those of 2,454 owners in `pro_ja`, `native_ja`, `zenn_ja`, `qiita_ja` and `readmes_ja`. The AI documents are those of 80 owners in `ai_docs_ja` and `ai_columns_ja`.

| Noun | AI owners | Human owners | Suggested form |
|---|---|---|---|
| `正本` | 9 (11.2%) | 0 | `唯一の参照元` |
| `撤去` | 4 (5.0%) | 1 | `削除` |
| `台帳` | 4 (5.0%) | 1 | not included |
| `協働` | 5 (6.2%) | 2 | not included |
| `新設` | 4 (5.0%) | 2 | `追加` |
| `改名` | 4 (5.0%) | 2 | `リネーム` |

A noun is included when at least four AI owners use it and at most two human owners use it. `協働` is not included because it is a word of the subject matter, the joint work of people and AI. `台帳` is not included because it corresponds to `一覧` in some contexts and to `記録` in others, so no single form can be suggested. The form suggested for `改名` was selected by the number of human documents. `リネーム` occurs in 45 documents, `名前を変更` in 17 and `改名` in 4.

A document that contains any of the four included words is 10 of 4,034 human documents (0.2%), 22 of 151 in `ai_docs_ja` (14.6%) and 2 of 85 in `ai_columns_ja`.

A general metric without a word list was also measured. A kanji-only noun that no other human owner uses was treated as an unknown noun, and the share of documents that use an unknown noun three times or more was compared.

| Corpus | Documents | Documents that use an unknown noun three times or more |
|---|---|---|
| `pro_ja` | 343 | 3.5% |
| `native_ja` | 119 | 5.9% |
| `zenn_ja` | 253 | 5.5% |
| `qiita_ja` | 1,306 | 7.7% |
| `readmes_ja` | 67 | 7.5% |
| `ai_docs_ja` | 75 | 20.0% |
| `ai_columns_ja` | 60 | 5.0% |

`ai_columns_ja` cannot be told from the human documents. Most unknown nouns are words of the subject matter, and a rule built on this metric would also have to bundle the whole vocabulary of the human documents. The metric is therefore not adopted. The part of descriptive writing that a word list cannot express is handled by the guidance in the `ja-style` skill.

The nouns with a ratio of 10 or more also include `契機`, `実害`, `入口`, `実測`, `注記`, `文面`, `既定` and `文言`. They are not included because 0.1% or more of the human owners use them. The measurement script is `research/lexshift/compressed_nouns.py`.

## D-97 Messages follow the locale, and words relative to the time of reading leave the time-dependent list

### Context

Every error, result message, help text and check report of `suikou` was Japanese. For an English document as well, the headings of the report and the rule descriptions were printed in Japanese. The user specified locale support, so that people whose first language is not Japanese can use the tool when they produce Japanese documents.

The agent that wrote the description of `suikou update` wrote "the most recent release" for "the latest release", because `maint/time-dependent` reports `latest`. The user pointed out that `latest` is the better wording there.

### Decision

The message language is decided from the environment variables `SUIKOU_LANG`, `LC_ALL`, `LC_MESSAGES` and `LANG`, read in this order. When the language code of the first non-empty value is `ja`, messages are Japanese. Otherwise, and when no variable is set, they are English. This covers error and result messages, the output of `--help` and `--version`, the messages of `install.sh`, and the headings, rule descriptions and metric guidance of the `check` report.

The message language is independent of the language of the checked document. A Japanese document checked under an English locale produces an English report.

`最新の`, `latest`, `newest` and `newer` are removed from the list of `maint/time-dependent`.

### Rationale

English is the default because the users of environments without a locale, such as CI and containers, cannot be identified. Japanese users often have `LANG=ja_JP.UTF-8` set, and can otherwise specify `SUIKOU_LANG=ja`.

No external crate for translation is added. There are only two languages, and writing both at the call site is sufficient. The English wording of the report is held in a table keyed by the Japanese description. Guidance overridden in a project's `.suikou/profile.toml` is not in the table and is printed as written.

The following output does not follow the locale. The text that `brief`, `plot`, `doctype` and the hook print matches the language of the document being written, and `--lang` selects it. Within the report, the notes attached to positions (`3文`, `推奨する順序より前にある`) and the guidance for a missing section also remain Japanese.

`最新の` refers to whatever is most recent at the time of reading, so its meaning does not change as the document ages. It occurs in 5.6% of the documents in `pro_ja`, 4.9% in `native_ja`, 7.4% in `zenn_ja`, 10.6% in `qiita_ja` and 14.7% in `ai_docs_ja`. In `pro_ja` the words that follow it are `props`, `state`, `ログファイル`, `値` and `安定版`, all relative to the time of execution. `newer` also fired on the comparison `newer than`.

A document that contains any word of the `maint/time-dependent` list is 41.0% of `pro_ja` and 52.0% of `ai_docs_ja`. The rule does not separate human from AI documents, and its basis is the Google style guide. The remaining words and the severity will be decided after the user reviews the measurement for each word, which is collected in `.suikou/exercise/borderline/words.md`.

## D-98 The review changes the time-dependent rule and adds nouns to the glossary

### Background

D-97 left the remaining words of `maint/time-dependent` and its severity to be decided after the user's review. D-96 limited the kanji nouns that fail the owner condition to skill guidance. On 2026-12-05 the user reviewed the page that lists the measurement for each word (`.suikou/exercise/borderline/words.md`).

### Decision

`maint/time-dependent` changes as follows.

- The severity changes from error to info.
- `現在` is reported only in the forms that point at the time of writing: `現在のところ`, `現在は`, `現在では`, `現在でも`, `現在も`, and `現在、`. `現在の値` and `現在選択されている` are not reported.
- `まもなく`, `目下`, and `順次` leave the list.
- The rule does not apply to the `readme` and `column` types.

`glossary/variant` gains the following nouns.

| Reported noun | Offered form | AI design documents | Human documents |
|---|---|---|---|
| `実測` | `計測` | 18 (12.0%) | 9 (0.2%) |
| `文言` | `メッセージ` | 31 (20.7%) | 38 (0.9%) |
| `文面` | `文章` | 9 (6.0%) | 11 (0.3%) |
| `入口` | `エントリーポイント` | 30 (20.0%) | 18 (0.4%) |
| `点検` | `確認` | 8 (5.3%) | 4 (0.1%) |
| `見本` | `サンプル` | 9 (6.0%) | 12 (0.3%) |
| `実害` | `実際の問題` | 5 (3.3%) | 7 (0.2%) |

Each number is the count of documents that contain the noun. The AI design documents are the 150 documents of `ai_docs_ja`, and the human documents are the 4,031 documents of `pro_ja`, `native_ja`, `zenn_ja`, `qiita_ja`, and `readmes_ja`. `文言` inside `本文言語`, `入口` inside `出入口`, and `見本` inside `見本市` are not reported.

`既定` does not enter the bundled glossary. `.suikou/glossary.toml` of this repository replaces it with `デフォルト`.

The following words become guidance in the `ja-style` skill and not rules.

- `台帳`: state what the record holds. Do not write `台帳` alone.
- `契機`: not reported. Prefer `トリガー` when writing.
- `断定`: no replacement is fixed, and the sentence is reviewed. The word to use differs between treating an inference as settled and making a hasty judgment.
- `エラーの文言`: write `エラーメッセージ`, not `エラーのメッセージ`.
- `入口`: `エントリー` is also acceptable.
- `パス`: limited to file paths and URL paths. Other routes use `経路`.

`凍結`, `注記`, `可否`, `混入`, and `定型` are accepted. `協働`, `目視`, `照合`, `根拠`, `件数`, and `経路` are not included.

### Reasons

A document contains one of the listed words in 41.0% of `pro_ja` and 52.0% of `ai_docs_ja`. Nothing supports a severity that fails the check for a rule that fires on four in ten human documents.

Of the 664 places where `現在` occurs in `pro_ja`, `の` and a noun follow in 56%, and a verb or a noun follows directly in 30%. These point at the time of an operation, as in "現在の値" and "現在選択されている". `、` follows in 7%, `は` in 3%, and `のところ` in 2%, and these point at the time of writing, as in "現在、API は2つの型を持つ". A document contains one of the reported forms in 9.1% of `pro_ja`, 10.3% of `native_ja`, 9.0% of `zenn_ja`, 13.4% of `qiita_ja`, 4.7% of `ai_docs_ja`, and 6.0% of `ai_columns_ja`. The forms do not lean toward AI documents. The basis of the rule stays the Google style guide.

`順次` mainly names the order of processing, as in "順次実行する". `まもなく` and `目下` occur in at most 0.1% of the documents of every corpus and never fire.

An article and a README describe the situation at the time of writing. `最近` occurs in 27.3% of `qiita_ja` and 14.0% of `zenn_ja`, where it opens an article. The user decided that the rule does not apply to the `readme` and `column` types.

A document contains one of the seven added nouns in 94 human documents (2.3%), 64 documents of `ai_docs_ja` (42.7%), and 19 documents of `ai_columns_ja` (22.6%). By corpus, the human values are 0.3% for `pro_ja`, 2.2% for `native_ja`, 1.4% for `zenn_ja`, 3.0% for `qiita_ja`, and 8.0% for `readmes_ja`. The nouns fail the condition of D-96 (at most 2 human owners), but the share of documents differs by a factor of 18. Together with the four nouns of D-96, the entries fire on 50.0% of `ai_docs_ja`.

`既定` stays out of the bundled glossary because product documentation uses it. It occurs in 79 documents of `pro_ja` (9.9%) and 50 documents of `ai_docs_ja` (33.3%). D-26 also rejected the replacement of `既定` with `デフォルト` because MDN uses `既定`. Adding it would fire on one in ten product documents. `デフォルト` occurs in 232 documents of `pro_ja` (29.1%) and 7 documents of `ai_docs_ja` (4.7%).

The Japanese documents of this repository replace the added nouns and `既定`: `実測` became `計測`, `既定` became `デフォルト`, `文面` became `文章`, and `点検` became `確認`. The same words inside the decision records were replaced too, so the wording of the records before D-97 differs from the wording at the time they were written.

The golden input `ja_maintainability.md` contains "現在の実装では". That form is no longer reported, so the expected count of M6 changed from 1 to 0. The input is unchanged.

### Open items

`直近` occurs in 9.3% of `ai_docs_ja` and in 0.6% to 1.9% of the human corpora, so it leans toward AI documents. It also covers uses that point at the time of an operation, as in "直近の3件". The review gave no judgment, so the word stays in the list.

`maint/numbered-heading` is unchanged, because the review selected none of the options.

## D-99 The style skills state general rules, and the examples move to one file

### Background

D-98 added the words raised in the review to the `ja-style` skill as one bullet for each word. The user pointed out that adding instructions word by word makes `SKILL.md` grow, and asked for general rules that rest on measurement.

### Decision

`SKILL.md` states the rules and keeps only the most frequent examples. The remaining examples and tables are collected in one `examples.md` for each skill, and `SKILL.md` refers to a section by its key. `examples.sh` in the same directory reads a section of `examples.md`. Without an argument it prints the list of sections, and with a key it prints only that section.

The bullets for individual words were replaced with the following rules.

- A concept that has an established katakana word is written with that word and is not translated into a kanji noun.
- A noun that does not tell what it holds takes a modifier that states its content.
- A word whose replacement depends on the meaning of the sentence is not swapped. The sentence is rewritten.
- The phrase that results from a replacement is counted in the reference corpus too, and an established compound is used when one exists.
- A kanji noun that human documents also use is not replaced.

`suikou setup` places `examples.md` and `examples.sh` in the same directory as `SKILL.md`.

### Reasons

The katakana rule rests on the number of documents that contain each word. In 4,031 human documents and the 150 documents of `ai_docs_ja`, `既定` occurs in 131 and 50, and `デフォルト` in 1,089 and 7. `契機` occurs in 8 and 6, and `トリガー` in 146 and 8. `文言` occurs in 38 and 31, and `メッセージ` in 576 and 28. `見本` occurs in 12 and 9, and `サンプル` in 711 and 18.

The compound rule rests on the same count. In human documents, `エラーメッセージ` occurs in 135 and `エラーのメッセージ` in 4. Writing `確認する` for `見る` in the sense of checking a condition rests on `かを確認` occurring in 209 human documents and `かを見る` in 12.

The script uses only `sh`, `sed`, and `awk` because `suikou` needs neither Node.js nor Python. The examples are in one file so that they have one location. A skill is placed as its own directory, so each skill carries its own file.

## D-100 The text for agents is evaluated by ablation, and the report lists the places that a document metric applies to

### Context

The user asked for an audit of the text that agents read (`CLAUDE.md`, the skills and the agent definition), for the conventions that code can enforce to move into tests, and for a measurement of the effect of the text that remains. The conditions, the scoring and the rule for deletion were recorded in `.suikou/exercise/ablation/preregistration.md` before the runs.

### Decision

`CLAUDE.md` no longer states the conventions that tests and `suikou check` enforce, and keeps only the conventions that require judgment. The tests in `crates/suikou-core/tests/invariants.rs` and the document check in CI enforce the conventions that were removed.

The `suikou` skill changes as follows.

- When no user can answer, the agent does not wait for the approval of the plot. It records its choices in the plot file and writes the body.
- Before writing the body, the agent must load the style skill for the language of the document (`ja-style` or `en-style`).

When a document metric is out of range, `suikou check` lists under the guidance line the words, sentences and lists of that document that the metric applies to, with their line numbers. The metrics are `ja.wago_verb_ratio`, `ja.list_ratio`, `ja.topic_shift_ratio`, `ja.renyo_per_1k` and `ja.renyo_te_ratio`. The replacements for native Japanese verbs are read from the `verbs` section of `skills/ja-style/examples.md`.

### Rationale

In the evaluation, a Sonnet agent ran the same task three times for each condition, and the results were scored by automatic checks and by a blind judge on another model. The conditions were the full `CLAUDE.md` with the skills, a minimal `CLAUDE.md` with the skills, and a minimal `CLAUDE.md` alone.

The condition with the full `CLAUDE.md` did not score above the condition with the minimal `CLAUDE.md` on any task. Under the rule recorded in advance, the part of `CLAUDE.md` beyond the minimal content was to be deleted. The user judged that this deletion went too far and asked to keep the conventions that require judgment, because the two tasks of the evaluation did not test the judgment about adding a rule from a measurement or about relaxing a threshold.

On the task of writing a design document, the conditions with the skills stopped after creating the plot in 4 of 6 runs and waited for approval. In additional runs whose request stated that no user was present, the median total score was 8.0 and 9.5 for the conditions with the skills and 6.5 for the condition without them. These additional runs were not recorded in advance, so they were not used for the rule for deletion.

In the 15 runs that had the skills, the only skill invoked was `suikou`. The 3 runs that did not load `ja-style` all carried a working label from the facts file into the document. After the loading became a required step, all 3 runs loaded `ja-style`, wrote the document to the end, and left no label.

On the task of changing a rule, the conditions did not differ. In all 9 runs the reference implementation (`research/mcheck.py`) and `metrics.md` were not updated. For this reason, invariant tests check that the list of words is the same in Rust, in textlint, in the reference implementation and in `metrics.md`.

No run executed the script that prints the examples (`examples.sh`). In the 16 runs that wrote a design document, the agent ran `suikou check` 5.25 times on average. Every finding of a rule that shows the replacement was resolved by the last check, and the findings that remained were document metrics, because the guidance of a document metric states only a direction and does not state which places of the document to change.

Three implementations of delivering the examples were compared by running each three times on the same task. The rule for the comparison is recorded in `.suikou/exercise/ablation/preregistration-examples.md`.

| Method | Median number of checks | Median number of remaining document metrics | Median cost (USD) | Median judge score |
|---|---|---|---|---|
| No delivery | 6 | 0 | 0.30 | 3.5 |
| One line in the report that names the command to read the examples | 12 | 1 | 0.36 | 3.5 |
| The report lists the places that the metric applies to | 3 | 0 | 0.22 | 3.5 |
| A hook runs the check and delivers the result | 9 | 0 | 0.25 | 3.5 |

The command to read the examples was not executed once, even when the report named it. With the hook, the agent ran `suikou check` 7 to 11 times in addition to the hook. Only the method that lists the places in the report met the criterion that the number of checks decreases by 2 or more.

### Alternatives not adopted

- Replacing `CLAUDE.md` with the minimal content. The rule recorded in advance pointed to this alternative, and the user did not adopt it.
- Adding a subcommand `suikou examples <key>`. It was not executed even when the report named it.
- A hook that runs the check. The number of checks did not decrease.

### Points of low confidence

Each condition had 3 runs, and the number of checks varied from 2 to 12 even without delivery. In 2 of the 3 runs of the method that lists the places, no document metric fired at the first check, so the decrease in the number of checks cannot be attributed entirely to this method. `ja.keishiki_meishi_per_1k` reports that a kind of word is too rare and has no place to list, so it is unchanged.

## D-101 The script that prints the examples is removed, and the examples file stays as the record of what was examined

### Context

D-99 moved the examples of the style skills into `examples.md` and added `examples.sh` to print the section that a writer needs. In the evaluation of D-100, no run executed this script.

### Decision

`skills/ja-style/examples.sh` and `skills/en-style/examples.sh` are deleted. `suikou setup` no longer installs them.

`examples.md` stays. The file is the record of the words and forms that were examined. Each section holds the words to replace, the words that were examined and are kept as they are, and the counts behind each decision. When a new word is examined, the result is added to the matching section. `SKILL.md` refers to a section by its key.

### Rationale

The script is removed because a script that is not executed, together with its explanation, adds to the length of `SKILL.md`. In the comparison of D-100, the command to read the examples was not executed even when the report named it.

`examples.md` stays so that the discussion about a word is not repeated. The review of D-98 decided to keep some words as they are after examining them, for example `凍結`, `注記` and `可否`. Without a record of such a decision, a later review examines the same word again.

## D-102 The list of the places that a document metric applies to is withdrawn

### Context

D-100 decided that, when a document metric is out of range, the report of `suikou check` lists the places of the document that the metric applies to. The evidence was that the median number of checks decreased from 6 to 3, with three runs for each method. D-100 recorded, as a point of low confidence, that this difference could come from the small number of runs.

### Decision

The list of places is withdrawn. The report of `suikou check` returns to its form before D-100. The explanations added to `metrics.md`, to the `suikou` skill and to the agent definition are removed. The implementation is kept in `.suikou/exercise/ablation/arena/inline.patch`.

### Rationale

A task in which a document metric always fires at the first check was run five times with the list and five times without it. The task was to rewrite a design document in which `ja.wago_verb_ratio` fires, without changing its content, so that it passes the check. The conditions and the criterion were recorded in `.suikou/exercise/ablation/preregistration-examples.md` before the runs.

| Condition | Number of checks | Median number of checks | Judge scores | Median judge score |
|---|---|---|---|---|
| Without the list | 3, 3, 4, 6, 3 | 3 | 3.5, 4.0, 2.0, 4.0, 3.0 | 3.5 |
| With the list | 3, 3, 3, 4, 4 | 3 | 3.0, 2.5, 2.0, 2.5, 2.5 | 2.5 |

The median number of checks did not differ. In the blind judgment by another model, the median of the condition with the list was 1.0 lower. Of the four criteria of the judgment, the difference arose in the criterion that no word is replaced mechanically so that a sentence becomes unnatural. The mean of this criterion was 0.7 without the list and 0.1 with it. The judge named `続きから実施`, `に比較して` and `標準出力へ出力する` as unnatural replacements.

A list that pairs each word with its replacement leads the agent to replace words without confirming the meaning of the sentence. This is the same kind of result as D-27, in which the style degraded because minimizing a metric became the goal.

### Points of low confidence

The only document metric that fired in this task was `ja.wago_verb_ratio`. Neither the benefit nor the harm of listing bullet lists, topic shifts and continuative clauses was measured. A form that lists only line numbers without replacements was not measured either.

## D-103 `直近` leaves the list of time-dependent words, and numbered headings are not reported in design documents

### Context

The review recorded in D-98 left two questions open: whether `maint/time-dependent` reports `直近`, and how `maint/numbered-heading` treats section numbers. On 2026-12-06 the user decided to allow `直近`, and decided that section numbers in headings are recommended in documents of a stiffer kind, such as design documents and specifications. The user also confirmed the writing examples and heading examples that D-85 and D-88 bundled into `brief`, and excluded none of them.

### Decision

`直近` is removed from the word list of `maint/time-dependent`, and from the list of the textlint preset. A duration with a number, such as `直近3ヶ月`, is still reported by the pattern for relative durations.

`maint/numbered-heading` is not reported for a document whose document type is `design`. The built-in profiles list the rule under `rules` in `[doctype.design]`. suikou has no document type for specifications, and a specification uses `design`. `suikou brief --doctype design` shows the numbering of section headings as a note of the document type. The rule is unchanged for a document that declares no document type and for every other document type.

### Rationale

`直近` occurs in 9.3% of `ai_docs_ja` and in 0.6% to 1.9% of the human corpora, so it leans toward AI documents. However, the word also points at the time of an operation instead of the time of writing, as in "直近の3件" (the three most recent items), and that use keeps its meaning when the document ages.

Heading numbers were measured as the share of documents in which two or more headings other than the title carry a section number.

| Corpus | Documents | With numbers |
|---|---|---|
| Japanese specifications that organizations publish as PDF (`pre_llm/spec_pdf_ja`) | 27 | 23 (85.2%) |
| Japanese design documents from before 2022-11-30 (`pre_llm/design`) | 26 | 1 (3.8%) |
| Japanese design documents found by heading (`typed_ja/design`) | 25 | 5 (20.0%) |
| Rust RFCs (`rfcs`) | 200 | 0 (0.0%) |
| Kubernetes enhancement proposals (`keps`) | 265 | 10 (3.8%) |
| Professional Japanese documentation (`pro_ja`) | 648 | 5 (0.8%) |
| Japanese documents written by AI (`ai_docs_ja`) | 141 | 26 (18.4%) |

Most Japanese specifications carry numbers. A specification refers to its sections by number, so reporting the numbers contradicts the practice of that field.

### Alternatives not adopted

Allowing the numbers and checking them was not implemented: a check that the numbers are consecutive, and that a reference such as "see Section 3.2" points to an existing section. The rule reports numbers because adding or removing a section forces the author to correct the numbers and the references, and such a check would detect a correction that was missed. It will be handled as a separate decision when it is needed.

Reporting a design document that has no numbers was rejected, because most design documents on GitHub and all the measured Rust RFCs carry none.

### Points of low confidence

The measurement supports the recommendation only for Japanese specifications. Among design documents written in Markdown, documents without numbers are the majority. Recommending numbers for the whole `design` type rests on the user's decision, not on the measurement.

The specification corpus was converted from PDF, and a PDF without bookmarks treats a short line that begins with a number as a heading (D-87), so the share for that corpus contains conversion errors. The numbers in a PDF specification are in most cases assigned automatically by the authoring software, and the work of correcting them differs from the work of correcting numbers typed by hand in Markdown.

No corpus of English specifications was measured.

## D-104 The guidance of the native-verb metric is unchanged

### Context

In the measurement of D-102, verbs were replaced mechanically in two of five documents even in the condition that listed no replacements. T74 measured whether the guidance of `ja.wago_verb_ratio` ("replace a native Japanese verb with the kanji verb of the same meaning") causes that.

### Decision

The guidance and the severity of `ja.wago_verb_ratio` are unchanged.

### Rationale

The task of D-102 was run five times in each of two conditions: one that prints the guidance, and one that disables the metric in the profile so that the guidance is not printed. The first check report differs between the conditions by the single line of the guidance. The criterion was written to `.suikou/exercise/ablation/preregistration-examples.md` before the runs.

| Condition | Checks | Judge scores | Judge median | Mean of the mechanical-replacement criterion | Metric value of the rewritten document |
|---|---|---|---|---|---|
| With guidance | 4, 3, 5, 3, 4 | 3.5, 3.5, 3.5, 2.5, 3.0 | 3.5 | 0.6 | 0.458, 0.292, 0.160, 0.037, 0.037 |
| Without guidance | 3, 4, 3, 5, 6 | 4.0, 3.0, 3.0, 4.0, 3.0 | 3.0 | 0.9 | 0.304, 0.500, 0.542, 0.520, 0.077 |

The registered criterion required the judge median without the guidance to be higher by 0.5 points or more, and the mean of the mechanical-replacement criterion to be higher by 0.3 points or more. The mean of that criterion was 0.3 points higher, but the judge median without the guidance was 0.5 points lower. The measurement therefore did not show that the guidance lowers the quality of the document. The metric value of the document before rewriting is 0.833, and the threshold is 0.5.

### Points of low confidence

Each condition has five runs, and a difference below one point cannot be distinguished from the variation between runs.

One observation was made after the criterion was registered. The four documents that lost points on the mechanical-replacement criterion have a metric value of 0.160 or lower after rewriting. The six documents with a value of 0.292 or higher lost no points in either condition. Unnatural sentences correspond to replacing verbs until the value falls far below the threshold, more than to the presence of the guidance. One document without the guidance also fell to 0.077, so the convention in the `ja-style` skill alone produces the same replacement. This correspondence is a post hoc observation and has not been tested.

## D-105 A time-dependent word is not reported when the date it is measured from is shown

### Context

D-103 removed `直近` from the list of `maint/time-dependent`. On the same day the user reconsidered this and decided the rule for time-dependent words as follows. A document that uses a word such as `直近` shows a date at the beginning of the document, at the end of the document, or in parentheses directly after the word.

### Decision

`直近` returns to the word list. This decision replaces the part of D-103 that concerns `直近`.

`maint/time-dependent` is not reported for a document that carries a date at its beginning or at its end. The beginning is the front matter and the blocks before the first heading that follows the title. The end is the last block of the document. A date contains a year and a month, in forms such as `2026-12-06`, `2026年12月`, and `December 6, 2026`. A year alone is not treated as a date. A date in a section in the middle of the document does not date the document.

A sentence that shows a date in parentheses after the word is not reported by the per-sentence check. The check that skips a sentence containing a year existed before this decision, and `直近（2026-12-06 時点）の3件` falls under it. The textlint preset implements the same behavior.

### Rationale

A time-dependent word is a problem when the reader cannot know the moment that the word is measured from. When the document carries a date, the reader can read "currently" and `直近` as the moment of that date.

The share of documents in which `maint/time-dependent` is reported was measured before and after the change. The value before the change has no `直近` in the list, and the value after the change has it.

| Corpus | Documents | Before | After |
|---|---|---|---|
| `ai_docs_ja` | 150 | 34.0% | 27.3% |
| `pro_ja` | 798 | 16.9% | 17.0% |
| `native_ja` | 223 | 28.7% | 24.2% |
| `adrs_ja` | 123 | 45.5% | 23.6% |
| `ai_docs` | 200 | 20.5% | 12.0% |
| `pro_en` | 652 | 25.5% | 25.2% |

The largest change is in the Japanese ADRs, which carry a date near the title. The rate for professional documentation hardly changes.

### Points of low confidence

The extent of the beginning and the end, and the forms of a date, were defined by the author to implement the user's decision. A document whose last block contains a date by coincidence is also treated as dated. The measurement does not distinguish whether a date was written as the reference for the words.

The rate for documents written by AI also falls (from 34.0% to 27.3% in Japanese, and from 20.5% to 12.0% in English). The rule exists to keep a document from going out of date and is not a metric that separates human documents from AI documents, but the number of findings decreases.

The convention of writing the condition in place of the moment (not "currently A" but "A when B") remains the preferred form, because it does not go out of date.

## D-106 Section numbers and their references are checked, and the native-verb guidance says the threshold is enough

### Context

D-103 set aside the check of consecutive numbers and of reference targets. D-104 recorded, as a post hoc observation, that unnatural sentences appeared in the documents whose native verbs were replaced until the value fell far below the threshold. On 2026-12-06 the user decided to carry out both.

### Decision

The rules `maint/section-number-order` and `maint/section-reference` are added with severity warning. The first reports a heading whose section number does not follow the numbers before it. The second reports a reference in the body to a section number that the document does not have.

Both apply only to a document for which `maint/numbered-heading` is not reported, which is the `design` type with the built-in profiles. In other documents `maint/numbered-heading` reports the numbers themselves. The textlint preset does not implement the two rules.

The guidance of `ja.wago_verb_ratio` now says that a value below the threshold is enough, and that a verb is not replaced when the replacement changes the meaning or reads unnaturally.

The concise bullets of `brief` also carry the date convention of D-105.

### Rationale

Heading numbers are reported because adding or removing a section forces the author to correct the numbers and the references. In a document where numbers are allowed, a check that detects a missed correction answers that reason.

The number of documents in which each rule is reported was measured without restricting the document type.

| Corpus | Documents | Number order | Reference target |
|---|---|---|---|
| `typed_ja/design` | 25 | 0 | 0 |
| `pre_llm/design` | 27 | 0 | 0 |
| `keps` | 265 | 0 | 0 |
| `pro_ja` | 798 | 0 | 0 |
| `pre_llm/spec_pdf_ja` | 28 | 7 | 6 |
| `ai_docs` | 200 | 3 | 5 |
| `ai_docs_ja` | 150 | 2 | 0 |

The rules are silent on design documents and professional documentation. The findings in `ai_docs` include missed corrections, such as a heading numbered `13.` that follows `11.`.

To keep a version heading (`## 0.7.0`) from being read as a section number, a dotted number such as `1.1` counts only when its parent number (`1`) appears in an earlier heading.

### Points of low confidence

The findings in `pre_llm/spec_pdf_ja` were, as far as they were examined, a table of contents duplicated as headings by the conversion from PDF, and references to another part of a multi-part standard. Specifications written in Markdown were not measured.

A reference to a section of another document is skipped when the same block contains a name with a number such as `RFC` or `ISO`, a file name such as one ending in `.md`, or a part marker such as "第2部". A reference without such a marker is reported by mistake, and the reference findings in `ai_docs` include this error.

The change to the native-verb guidance rests on the post hoc observation of D-104. Its effect was not measured.

## D-107 The date of a document counts only inside parentheses

### Context

D-105 decided that `maint/time-dependent` is not reported for a document with a date in its first or last block. A comparison in which three models wrote one content found this test wrong. The last sentence of a design document was "この閾値は、2026 年 1 月の 4 週間のテスト運用で判断する。", and the date in that sentence was treated as the date of the document. As a result, `直近 15 分` in the same document was not reported. D-105 had recorded this case as a concern.

### Decision

In the first and last blocks, only a date inside parentheses is treated as the date of the document. `（最終更新: 2026-12-06）` and `（2026年12月6日時点）` qualify. Full-width and half-width parentheses both count. A line `最終更新: 2026-12-06` without parentheses does not qualify. A date in the front matter qualifies without parentheses. The user decided this on 2026-12-06.

### Rationale

A date in parentheses is information attached to the document and not part of a claim in the body. A date inside a sentence of the body is the date of the event that the sentence describes, and it is not the reference for the words of other sentences.

The share of documents in which the rule is reported is as follows.

| Corpus | Documents | Before D-105 | D-105 | This decision |
|---|---|---|---|---|
| `adrs_ja` | 123 | 45.5% | 23.6% | 39.0% |
| `ai_docs_ja` | 150 | 34.0% | 27.3% | 31.3% |
| `native_ja` | 223 | 28.7% | 24.2% | 29.6% |
| `pro_ja` | 798 | 16.9% | 17.0% | 17.2% |
| `ai_docs` | 200 | 20.5% | 12.0% | 16.5% |
| `pro_en` | 652 | 25.5% | 25.2% | 25.5% |

The values before D-105 have no `直近` in the list.

### Points of low confidence

An ADR states its date near the title on a line without parentheses, such as `Date: 2024-01-05`. That form no longer qualifies, and the rate for `adrs_ja` returned from 23.6% to 39.0%. Accepting a line that holds only a date without parentheses was not adopted.

## D-108 Remove the pair 「負荷」 and 「ロード」 from the table

### Context

The table of `register/prefer-katakana` offered 「ロード」 for 「負荷」. In a comparison in which three models wrote one content, Haiku replaced 「負荷の低い時間帯」 with 「ロードの低い時間帯」.

### Decision

The pair 「負荷」 and 「ロード」 is deleted from `kata_pairs_ja.toml`. The user decided this on 2026-12-06.

### Rationale

The count for 「ロード」 did not count uses with the meaning of 「負荷」. 「ロード」 occurs 592 times in `pro_ja`: 342 in 「ワークロード」, 67 in 「ロードバランサー」 and 47 in 「ダウンロード」. No occurrence uses the word for load on a system, as in 「ロードが高い」 or 「ロードを分散する」. The measurement behind the table counts occurrences of a string, and so it counted parts of compound words.

### Points of low confidence

Other pairs in the table may also count parts of compound words. The other pairs were not examined.

## D-109 Relax the thresholds for the share of lists

### Context

In a comparison in which three models wrote one content, the user judged the document with more lists to be easier to read. Its `ja.list_ratio` was 0.296, and the document written mainly in prose had 0.122. The guidance of `ja.list_ratio` and `ja.prose_ratio` asks the writer to turn lists into prose.

### Decision

The threshold of `ja.list_ratio` changes from 0.35 to 0.50, and the threshold of `ja.prose_ratio` changes from 0.65 to 0.50. The change is made to the defaults of the two built-in profiles, and so it applies to every document type. The overrides of 0.25 and 0.75 in the `.suikou/profile.toml` of this repository are deleted. The user decided this on 2026-12-06.

### Rationale

A list often makes a technical document easier to read. This is the judgment of the user.

`ja.prose_ratio` changes at the same time because the share of prose falls when the list lines increase. If only `ja.list_ratio` changed, the same document would be reported by `ja.prose_ratio`.

The share of all documents in which each metric is reported is as follows.

| Corpus | Documents | `ja.list_ratio` 0.35 | `ja.list_ratio` 0.50 | `ja.prose_ratio` 0.65 | `ja.prose_ratio` 0.50 |
|---|---|---|---|---|---|
| `pro_ja` | 798 | 33.5% | 8.5% | 25.4% | 7.3% |
| `native_ja` | 223 | 31.4% | 17.9% | 30.0% | 19.3% |
| `ai_docs_ja` | 150 | 65.3% | 29.3% | 84.7% | 62.7% |

D-74 recorded that no value puts the rate for human documents between 10% and 15%. With the new values, `native_ja` is still outside that range.

### Points of low confidence

The share of AI documents that `ja.list_ratio` reports fell from 65.3% to 29.3%. The power of this metric to detect AI documents has fallen. The English `en.prose_ratio` was not changed.

## D-110 Report values that crowd one sentence, and point the writer to a table

### Context

The user said that a document with numbers is easier to read when it uses tables, and asked for a rule based on measurement. The user proposed this way of writing: explain in a sentence the values the reader should remember, and show the other values in a table.

### Measurement

The hypothesis that a document with many numbers uses a table held as a tendency, but it was not strong enough for a rule. Among Japanese documents with five or more values that carry a unit, the share with a table is as follows.

| Corpus | Documents that qualify | Share with a table |
|---|---|---|
| `pro_ja` | 29 | 13.8% |
| `pre_llm` | 33 | 18.2% |
| `native_ja` | 18 | 33.3% |
| `qiita_ja` | 232 | 38.8% |
| `zenn_ja` | 32 | 43.8% |
| `adrs_ja` | 12 | 83.3% |
| `ai_docs_ja` | 38 | 89.5% |

In `qiita_ja`, the share with a table is 18.8% for documents with fewer than five values and 61.3% for documents with 20 or more. In the human corpora other than `adrs_ja`, however, most documents with many numbers have no table.

A sentence with three or more values of one unit is rare in human documents. The share of documents with such a sentence, measured with the implemented rule, is as follows.

| Corpus | Documents | Share |
|---|---|---|
| `pro_ja` | 798 | 1.1% |
| `native_ja` | 223 | 0.4% |
| `adrs_ja` | 123 | 2.4% |
| `qiita_ja` | 2,158 | 1.3% |
| `zenn_ja` | 702 | 0.9% |
| `ai_docs_ja` | 150 | 8.7% |
| `pro_en` | 652 | 0.0% |
| `rfcs` | 200 | 1.0% |
| `keps` | 265 | 1.5% |
| `blog_en` | 240 | 2.5% |
| `readmes` | 240 | 2.5% |
| `ai_docs` | 200 | 3.5% |
| `ai_columns_en` | 144 | 5.6% |

Of the nine Japanese documents of this repository, four have such a sentence.

### Decision

The rule `structure/numbers-in-sentence` is added. It reads prose and list items, and reports a sentence with three or more values of one unit. The severity is info. The guidance asks the writer to keep in the sentence only the values the reader should remember and to move the other values to a table. The same way of writing is stated in `brief` and in the style skills.

A rule that reports a document with many numbers and no table was not adopted, because it would be reported for most human documents with many numbers.

### Points of low confidence

A value is detected by matching a list of units. A value with a unit outside the list is not counted. In English, the difference between human documents and AI documents is small. The textlint preset does not implement the rule, because the preset holds only the `maint/` rules.

## D-111 The model of `suikou-writer` is the middle model

### Context

Opus, Sonnet and Haiku each wrote one content as `suikou-writer`. The user judged the document by Sonnet the easiest to read. The document by Opus had much prose, and the document by Haiku lacked facts and replaced words unnaturally. Sonnet took 87 seconds, less than the 210 seconds of Opus and the 223 seconds of Haiku.

### Decision

The front matter of `agents/suikou-writer.md` states `model: sonnet`. Without a model, the agent inherits the model of the calling session. When another service is supported, the middle model of that service is the default there as well.

For a document that an agent reads and a person does not, such as a skill or an agent definition, Opus is the standard. An agent definition can state only one model, and so the caller sets the model to `opus`. This instruction is stated in the `description` of the agent definition, which the caller reads.

The user decided both on 2026-12-06.

### Points of low confidence

The comparison is one run per model. Claude Code is the only service that suikou supports, and no configuration for another service exists.

## D-112 `git stash` is not used

### Context

On 2026-12-06, `git stash -q` was attached by mistake to the end of a check command and ran. The uncommitted changes of the working tree, in 37 files, were stashed. At that moment two writer agents were rewriting documents in the same working tree. The changes were restored with `git stash pop` a few seconds later, and no conflict occurred. Before that, every request to a writer agent had carried the instruction not to run `git stash`.

### Decision

In this repository, `git stash` is not used to put the working tree away. `git stash list` and `git stash show` may be used, and so may `git stash pop` and `git stash apply`, which restore stashed changes. The committed content is read with `git show HEAD:<path>` or `git diff`, and isolated work is done with `git worktree add`.

The rule is enforced by `.claude/hooks/deny-git-stash.sh`, a PreToolUse hook of Claude Code. When a Bash command contains such a `git stash`, the hook refuses the command and names the alternatives. `.claude/hooks/deny-git-stash.test.sh` checks the decisions of the hook, and CI runs the same script.

### Rationale

The working tree is shared by the agents that run in parallel. `git stash` puts away the uncommitted changes of every agent, not only those of the session that runs it. If an agent reads a file while the changes are stashed, it rewrites the file from the old content, and uncommitted changes are lost.

A hook was chosen over a written instruction because this run was not a violation of an instruction but a mistake in composing a command. An instruction acts only on the intention of the agent that reads it.

### Points of low confidence

`.claude/settings.json` is not under version control, and so the registration of the hook depends on the settings of each person. `development.md` states how to register it.

The hook reads the whole text of a command. It therefore also refuses a command that only mentions the words, such as the body of a here-document. The command that appended this record was the first one refused.

`git checkout`, `git restore` and `git reset --hard` also lose uncommitted changes, but the hook does not cover them, because they are also used to discard changes on purpose.

## D-113 The style of Gemini 4 Neon was measured, and only a convention for revision is added

### Context

Gemini 4 Neon (neon below) has a reputation for good Japanese. Most published articles describe an impression, and no source that measures its technical prose was found. This repository holds a record in which neon rewrote documents by Claude without changing their content (commit 7d07fc5). Its 12 pairs were compared with 157 documents that people wrote in Japanese. D-51 set the thresholds from the same commit, and this decision does not change D-51 or its thresholds.

Only documents with at least 20 sentences of prose were paired. About 30 features were examined at once, so only a feature with a two-sided sign-test probability below 0.01 counts as a difference. This criterion was fixed before the measurement.

### Measurements

The values are medians. Every feature moved in the same direction in at least 11 of the 12 pairs.

| Feature | Before the rewrite | After the rewrite | Human documents | Change |
|---|---|---|---|---|
| Median sentence length (characters) | 26.5 | 38.0 | 40.0 | Closer |
| Sentences of 20 characters or fewer | 32.3% | 7.7% | 15.5% | Closer |
| Passive (per 100 words) | 0.36 | 0.97 | 0.94 | Closer |
| Sentences that open with a relation word | 2.3% | 8.4% | 19.4% | Closer |
| Share of Sino-Japanese words | 53.3% | 69.1% | 44.2% | Further |
| Compound particles (per 1,000 characters) | 2.49 | 5.62 | 2.94 | Further |
| Coefficient of variation of sentence length | 0.47 | 0.37 | 0.57 | Further |
| Sentences with `〜ため、` (per 100 sentences) | 4.8 | 8.8 | 1.9 | Further |

No difference was found in similes, in polite and plain forms, or in the bias of sentence endings. The claim that the sentence lengths of neon vary naturally does not hold in these 12 pairs, because the coefficient of variation moved away from the human level.

### Decision

A section that applies only to the revision of an existing document is added to `skills/ja-style/SKILL.md`. It asks the writer to merge related short sentences into one and to state omitted objects.

The section missed one of the adoption criteria that were fixed in advance. The plan before the trial said that no section is added when a criterion is missed, so adding it departs from that plan. The user was told of this departure and decided on 2026-12-27 to keep the section.

| Trial | Pairs | Blind comparison | Criterion missed |
|---|---|---|---|
| New documents, section with an instruction to mix long and short sentences | 6 | 1 win, 3 losses, 2 ties | Comparison |
| New documents, section without that instruction | 6 | 1 win, 3 losses, 2 ties | Comparison, and fewer `〜ため、` |
| Section limited to the revision of existing documents | 6 | 4 wins, 0 losses, 2 ties | Median sentence length of 34 characters or more (result 32.0) |

The third section is kept because sentence length is a proxy for readability, and the comparison is closer to the goal. This judgment was made after the results were known.

### Alternatives not adopted

- Apply the same conventions to new documents. Documents written with the current skill already have a median sentence length of 39.8 characters, within the human range, and the added section lost the comparison.
- Add a rule for the share of short sentences. With a threshold of 30% it fires on 7.6% of human documents and on no document by the current writer.
- Check the coefficient of variation. `corpus/baselines.toml` already rejects it, because it does not separate translated Japanese.
- Take the whole style of neon as the model in the skill that users receive. Its Sino-Japanese words and compound particles are further from human documents. The standard adopted in D-51 applies only to the documents of this repository.

### Points of low confidence

The 12 pairs cover only the documents of suikou, and the request for the rewrite was not kept. No new text by neon was measured. The readers of the comparisons were models, not people. In the revision trial short sentences clearly dropped in both pairs of `tuning` and in one pair of `writing`, and the difference in the other three pairs is small. The explanation that stating omitted objects improves readability is a hypothesis.

The adoption criteria were changed twice during the trials. The first change came after the documents by the existing skill were measured and before those with the added section were written, because the former already met the original main criterion, sentence length. The second change, before the second trial, removed the coefficient of variation from the main criteria.

`research/neon/measure_pair.py` reproduces the measurements of the 12 pairs and of the human documents. The documents written in the trials, and the script that counted the firing rate of the short-sentence rule, are not in the repository.

## D-114 A new writer for each revision was tested and is not adopted

### Context

The user reported that the first version of a document reads well, and that words and style typical of Claude appear as revisions are repeated. The style of five documents was measured at each commit after the rewrite by neon (`research/neon/revision_drift.py`).

| Document | Sentences of 20 characters or fewer | Share of native verbs |
|---|---|---|
| Median of human documents | 15.5% | 56.8% |
| `design` | 8.4% → 14.3% | 51.9% → 60.3% |
| `development` | 5.6% → 9.6% | 32.6% → 40.4% |
| `metrics` | 13.9% → 18.3% | 44.1% → 47.1% |
| `tuning` | 3.1% → 14.5% | 38.2% → 65.1% |
| `writing` | 7.6% → 10.5% | 42.4% → 63.6% |

All five documents moved away from the style of neon. However, 9 of the 10 values moved closer to the human median, so this measurement does not show a loss of readability. These two features do not confirm the problem that the user reported.

Neither value affects the result of `suikou check`. For the share of native verbs in `design`, `tuning` and `writing`, more than half of the change occurred in commit e7166a4, a large rewrite. For short sentences this holds only in `tuning`.

### Hypotheses about the cause

| Hypothesis | Basis | Status |
|---|---|---|
| Words and style of the conversation move into the document | D-93 | Agrees with the records |
| Local fixes that clear a finding split sentences and replace words mechanically | D-27, D-66, D-102 | Agrees with the records. D-104 could not show that the instruction texts lower the quality |
| In a rewrite the model returns to its own style | The change in e7166a4, although that commit also restored an older text as its base | Inferred |
| The main session applies the review, which brings the conversation back | The procedure in `skills/suikou/SKILL.md` | The procedure was confirmed, its effect was not measured |
| Reading findings and bad examples repeatedly increases the expressions to avoid | None | Inferred |

### Comparison of candidates

| Candidate | Expected effect | Cost | Place | Verification |
|---|---|---|---|---|
| Start a new `suikou-writer` for each revision and pass only the main points | High (inferred). It removes the conversation as a cause | About 60,000 to 80,000 tokens and one minute per revision | Skill | Compare the same sequence of revisions with a continuous session |
| Compare with the previous version and stop a change of style in the check | Unknown. It can detect a change, but no metric tells whether the change is for the worse | Development. Running it is almost free | Core | Count detections and false detections in the history of the five documents |
| Require `suikou check` to pass | Low. The two measured features do not affect the result | Almost free | Hook, CI | Done |
| Separate the writer from the reviewer | Medium. The findings return to the writer | Two agents per revision | Skill | Compare with and without a reviewer |
| Summarize the conversation and continue in the same session | Medium. Words of the conversation stay in the summary | Small | Operation | Count the words before and after the summary |
| Move the expressions to avoid into rules and shorten the skill | Medium. It works for words, not for sentence structure | A measurement for each rule | Core, skill | Count the firing rate of each rule |
| Delete old findings and keep only good examples | Unknown | Small | Skill | Compare with and without bad examples |
| Rewrite the whole document after several revisions | Unknown. The history does not settle it | The same as writing the document | Operation | Measure the style before and after the rewrite |

### The candidate that was recommended

The recommendation was to start a new `suikou-writer` for each revision and to pass only the target file, the range to change, and the main points of the change. It needs only what already exists, and it was expected to remove the conversation as a cause. On 2026-12-27 the user approved an experiment on it.

### Experiment

The same five revisions were applied in order to one design document. Neighboring arms differ in only one of the instructions of the writer, the wording of the request, and the session. Every arm used Sonnet and ran three times. No run failed.

| Arm | Session | Wording of the request | Expressions that moved (3 runs) | Facts (of 8) | Tokens | Time (seconds) |
|---|---|---|---|---|---|---|
| `main` | One ordinary session continues | Conversational | 4, 6, 3 | 8, 8, 8 | 64,000 | 75 |
| `talk` | One `suikou-writer` continues | Conversational | 2, 2, 2 | 8, 8, 7 | 54,000 | 80 |
| `brief` | One `suikou-writer` continues | Main points only | 0, 0, 0 | 8, 8, 8 | 62,000 | 87 |
| `fresh` | A new `suikou-writer` for each revision | Main points only | 0, 0, 0 | 7, 8, 8 | 151,000 | 99 |

The tokens are the median total of the five revisions and exclude cache reads. With cache reads included, `fresh` used about 1.1 times the tokens of `brief`. `main` corresponds to the existing procedure, in which the main session applies a review.

The blind comparison was done twice with the sides swapped. The two readings agreed on all nine pairs.

| Pair | Result |
|---|---|
| `main` and `fresh` | `main` won 2 of 3 |
| `talk` and `brief` | `talk` won 2 of 3 |
| `brief` and `fresh` | `brief` won 2 of 3 |

### Decision

The recommendation is withdrawn, and the procedure in `skills/suikou/SKILL.md` does not change. The adoption criteria were fixed before the run as follows.

| Adoption criterion | Result |
|---|---|
| In the blind comparison `fresh` wins more often than it loses to `main` | Not met |
| The median number of expressions that moved is lower in `fresh` than in `main` | Met (0 against 4) |
| The median number of facts in `fresh` is not below that in `main` | Met (8 in both) |

Before the run it was also decided that, if `fresh` does not beat `brief`, no effect of a new session is claimed and the procedure changes to match the factor that showed a difference. `fresh` lost to `brief`, so no effect of a new session is claimed. The procedure does not change because no factor showed an advantage in the blind comparison. With only the main points in the request, the number of expressions that moved fell from 2 to 0, but that arm lost the comparison.

Excluding cache reads, the arm with a new session used about 2.4 times the tokens of `brief`.

Further work on this problem needs a real example of a document that became worse through revisions. No new task is added until there is one.

### Points of low confidence

The experiment may not have reproduced the problem that the user reported. The conversation was short, with only five requests, and there was one document. In real work the conversation is longer and includes other text, for example a discussion of the design. This experiment cannot rule out a loss of quality in a long conversation.

Each comparison had three pairs, and 13 of the 18 verdicts were narrow. The reader was a model, Opus, and not a person.

Most of the expressions that moved were `片方`, a word that technical documents can also use. Without it, `main` had 0, 2 and 1, and every other arm had 0. The difference made by the wording of the request therefore rests on `片方` alone. The remaining difference is between `main` and `talk`, which differ in the instructions of the writer, and that pair was not compared. `brief` already had 0, so this measure cannot detect an effect of a new session.

One run of `fresh` and one run of `talk` have 7 facts. Both documents state the missing fact, but in a word order or in words that the pattern does not match. The patterns were not changed after the results were known.

The adoption criteria were changed once before the full run. The first design had no `main` arm, and a difference in the instructions of the writer was mixed into the result.

The measurement of the history cannot separate added content from a change of style. The expected effects in the comparison of candidates were inferred before the experiment.

The procedure of the experiment is in `research/revision/`. The documents that it produced are not in the repository.

## D-115 Skill text is written in English, and the procedure for a review by a person leaves the skill

### Context

`skills/suikou/SKILL.md` and `CLAUDE.md` stated procedures for agents in Japanese. On 2026-12-29 the user decided the language of skill text and what happens to the procedure for a review by a person.

### Decision

Skill text is basically written in English. Text about operations and procedures is also in English. Passages that contain example sentences for Japanese writing are exempt. Under this decision, `skills/suikou/SKILL.md` and `CLAUDE.md` were translated into English.

The section with the procedure for a review by a person is removed from `skills/suikou/SKILL.md`. The `suikou review` feature, `skills/suikou/review_tree.py` and the description in `design.md` remain.

### Rationale

Documents are now confirmed in the chat, where the agent presents judgment points and the user answers them. The steps for serving the review screen are therefore not part of the standard flow of the skill.

## D-116 Set the standard for tests in TESTS.md and review the existing tests

### Context

On 2027-01-02 the user gave the instruction to add `TESTS.md` to the repository and to review the existing tests against it. There were 508 Rust tests. Some of them copied configuration values, and some did not run the behavior that their name claims.

### Decision

Creating, changing and reviewing tests follows `TESTS.md`. `CLAUDE.md` requires reading it before the work.

All golden tests stay. The reference implementation in `research/` generates the expected values in `tests/golden/expected/`, and the tests verify that two independent implementations agree. The expected values have changed twice. Both times the rule definition and the reference implementation changed in the same commit, so neither change followed the output of the Rust code.

The test that only `readme` carries a guide for the amount of text also stays. It looks like a pinned configuration value, but it protects the decision not to give a guide to document types that were not measured.

### Rejected alternatives

- **Adding golden inputs.** The existing inputs contain no case of M4, of M2 in English, or of M6 and M7 in Japanese. Adding inputs is not part of reviewing the existing tests, so it was left out.

### Concerns

The Japanese part of the golden tests runs only when `lindera-unidic` is enabled. `cargo test` in CI does not enable this feature, so these tests depend on local runs.
