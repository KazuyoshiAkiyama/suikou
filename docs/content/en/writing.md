---
title: "Writing"
doctype: "reference"
---

This reference defines the standards and procedures for authoring documentation with suikou, covering the writing workflow, how sentences are put together, word selection, and README structure.

Architecture details and fixed invariants appear in [Development](development.md). Threshold calibration for custom repositories appears in [Tuning](tuning.md).

## Writing workflow

A document is written in a fixed order: settle the structure, write the prose, and check once at the end. Keeping to that order gets the structure right in the first draft, which leaves the check with only small corrections to make.

### Choosing the document type

The first step is to choose a type. Types are divided by what the reader is trying to do, and answering at most two of the questions printed by the following command selects one.

```sh
suikou doctype          # the questions and the list of types
suikou doctype --list   # the list of types only
```

A reader who wants to carry out a task step by step is served by `howto`, for example, and a reader who wants to understand why a design was chosen is served by `design`.

Markdown pages under `docs/content/` specify `doctype:` in their front matter. Files that cannot contain front matter declare their doctype under `[paths]` in `.suikou/structure.toml`. Specifying a doctype enables verification of mandatory sections and their recommended ordering.

### Settling the structure before the prose

Authoring begins with an outline rather than full prose.

```sh
suikou plot docs/content/en/example.md --doctype design
```

This command creates a plan file under `.suikou/plans/` listing each section heading alongside the question that section must answer. Enter each section's claim in one line and obtain approval before writing the prose. A claim that cannot be stated in one line indicates a section that has not been thought through: a section labelled only "design background" has not decided what about the background it will say, whereas "the current implementation cannot vary thresholds per document" is ready to be written.

The `Paragraphs and intent` field takes the paragraphs of that section with the intent of each; ask the user about a paragraph whose intent cannot be settled rather than filling it in by guesswork.

Plan files remain excluded from version control because they capture intermediate planning rather than final deliverables. When the document structure changes during drafting, update the plan file accordingly, since `structure/plot-mismatch` flags discrepancies between the document and its plan.

### Reading the guidance before writing

Prompts generated for language models incorporate the target doctype.

```sh
suikou brief --doctype design --lang en
```

The generated brief gives each section's guiding question and affirmative writing guidelines before it lists prohibitions, because prohibitions alone tell a writer what to avoid without settling what to write.

### Checking and revising once

Run `suikou check` on each page when it is written. A page passes when it has no errors or warnings; info-level diagnostics serve as advice.

Read the whole report and apply the fixes in one pass instead of fixing findings one at a time. Fixing them singly and re-running the check lets one fix raise another finding: replacing Sino-Japanese words in response to the kango ratio alone, for example, brings on a finding about native Japanese words, whereas reading both together allows a word that triggers neither.

Reducing every metric to zero is not an objective. The kango ratio is reported at info level; an earlier attempt to reduce it to zero turned 検証 into 確かめ and degraded the register across all Japanese pages (recorded in D-27). To reduce the kango ratio, substitute an established loanword rather than a native verb.

### Having a person read it

Use `review` when a person is going to read what was written.

```sh
suikou review docs/site --content docs/content
```

The command serves the built site and records the comments a reader places on a word, a sentence, or a paragraph in the browser, together with their positions in the source, under `.suikou/review/`. Uncommitted changes are shown in red, and hovering over red text shows what stood there before, so the reader can see both what changed and how.

## Putting sentences together

The guidance in this chapter rests on measured differences between technical writing by people and by AI. The measurements were first taken on Japanese documents and then repeated on English ones; the scripts are in `research/coherence/`, and D-62 to D-67 in the decision record have the reasoning. The Japanese examples below illustrate the forms, and the English measurements come first because the same tendencies appear in English.

### What the English measurements show

The English corpora give the same direction as the Japanese ones. AI documents open fewer sentences with a relation word or a word that points back, give fewer examples, and contain more short sentences than human reference writing.

| Measure | Reference docs | Rust RFCs | KEPs | ADRs | READMEs | AI documents |
|---|---|---|---|---|---|---|
| Later sentences opening with a relation word | 22.2% | 22.6% | 17.6% | 9.5% | 9.1% | 3.9% |
| Later sentences opening with a relation word or a word that points back | 38.2% | 46.5% | 40.3% | 29.5% | 18.6% | 13.4% |
| Examples per thousand words (mean) | 4.10 | 2.71 | 1.17 | 1.64 | 1.43 | 0.70 |
| Documents with no example | 8.3% | 7.7% | 31.2% | 54.5% | 35.4% | 58.1% |
| Sentences of eight words or fewer | 9.4% | 8.3% | 9.4% | 9.5% | 16.9% | 17.1% |

In practice this means opening a later sentence with `However`, `For example`, or `As a result` where the relation would otherwise be left to the reader, picking the subject up with `This` or `These`, and keeping the clause that gives a reason instead of cutting the sentence short. Wordy forms such as `in order to` and `there is` are, as in Japanese, rarer in AI documents than in human ones, so removing them is advice for one's own drafts, not a mark of AI writing.

None of this is a `check` rule for English. READMEs written by people sit close to AI documents on every row, so a threshold that caught AI documents would fail human READMEs; D-67 records the firing rates. The guidance is given by `suikou brief --lang en` for the explanatory doctypes.

### Showing the relation to the previous sentence

From the second sentence of a paragraph on, each sentence shows what it is with respect to the one before it: a condition, a purpose, a means, a reason, a consequence, a concession, a contrast, an example, or a restatement. A relation word goes in where the order of the sentences alone does not make the relation readable.

Take the two sentences `設定を読む。検査する。` ("Read the settings. Run the check."): nothing in the text says how reading relates to checking. Written as `設定を読む。これにより検査の対象が決まる。` ("Read the settings. This determines what is checked."), the second sentence is visibly a consequence of the first.

When a sentence is split to reduce renyo joins, the work does not end with the split. Splitting removes the order or the causation the original sentence carried, so the relation has to be restored afterwards with a subordinate clause or a relation word. A run of short sentences is itself a mark of AI writing: the median sentence in human documents is about 49 characters, against 25 to 27 in AI documents.

Relation words should not lean on a single word. Chaining sentences with `そのため` alone flattens the flow. In human-written procedures, `例えば` makes up 15.1% of relation words, `しかし` 9.2%, and `ただし` 8.6%, with none of them dominating.

### Carrying the topic over

When a later sentence of a paragraph states a topic, that topic should link to the previous sentence. The link can be made in the following ways.

- Omit the topic. In Japanese, leaving a continuing topic unstated is the natural form.
- Pick it up with a word that appeared in the previous sentence.
- Use a word that points back, such as `これ`, `その`, or `前者`.

The form to avoid is a topic made of a word the previous sentence never used. In `閾値の較正は外れ値境界を使う。標本の数は少ない。` the topic of the second sentence appears nowhere in the first, so the reader has to supply the relation between the two. `この較正は標本が少ないと破綻する。` picks the topic up from the sentence before.

The share of sentences whose topic has no such link is 20.8% to 25.7% at the median for human documents and 31.1% for AI documents. AI prose sets up a topic, closes the sentence at once, and opens the next on a different topic, whereas human writing keeps one subject in view and develops it. `ja.topic_shift_ratio` reports a finding when the share exceeds 0.40.

### Examples and restatements along the line of reasoning

In types meant to explain, such as design, decision, and overview, write the route to the conclusion as well as the conclusion. Put a concrete example after an abstract claim, and a restatement in other words after a dense one.

In human technical writing, 8.5% to 19.6% of relation words introduce an example, against 0.0% in AI writing. AI documents state a claim and move on to the next, which leaves the reader unable to confirm what the claim refers to.

Examples and restatements belong only where the reader needs them, however. Adding sentences in order to reach a share produces sentences that give the reader nothing. The guidance does not apply to procedures and references either: where a fixed form is expected, examples and restatements interrupt the steps.

### Condensing without compressing

Remove the words that only prop a sentence up and carry no meaning, and keep the words that carry it. This is condensing. It is a different operation from compressing, which packs meaning into a single word, and it must not lead to coining terms.

| Wordy form | Condensed form |
|---|---|
| 検査を行う | 検査する |
| 閾値に関する規則 | 閾値の規則 |
| 設定において指定する | 設定で指定する |
| 不合格になるという判定 | 不合格の判定 |
| 計測することが可能である | 計測できる |

The operation corresponds to what plainlanguage.gov calls hidden verbs: turning a verb into a noun calls for a light verb to hold the noun up, and the sentence grows. In English the same pattern is "perform an inspection" for "inspect".

Condensing is not cutting sentences short. What goes is the word without meaning, not the clause that gives a reason or a condition; removing clauses to shorten a sentence takes away what the reader needs to follow the reasoning.

The table is not to be applied mechanically. Changing `実験において観測された` to `実験で観測された` brings the sense of place forward, for example, so each case is read and replaced only once the meaning is confirmed unchanged.

### Commas after the topic and the conjunction

In human documents most commas come directly after the topic: 30.3% of them in translation and 26.8% in procedures, while those after a renyo form stay at 10.6% to 14.5%.

Prose should therefore not lean on chaining clauses with renyo forms. A run of sentences shaped like `設定を読み、検査し、結果を返す。` grows long without stating how its clauses relate. Rewrite such a sentence into a form that shows the relation, as in `設定を読んでから検査し、その結果を返す。`.

## Selecting terminology

Terminology decisions rely on established usage rather than personal intuition. Authors verify standard expressions before finalizing wording. Whether to write `読み手` or `読者`, for example, is not a matter of taste: the reference corpus holds zero of the first and thirteen of the second, so only one of them is used in this field.

### Fixed evaluation order

Evaluating vocabulary rules in an arbitrary sequence produces inconsistent results, so checks follow a fixed order.

**Constraints** apply first to filter out invalid candidates. **Preferences** apply next to rank the remaining options, followed by spelling conventions and glossary recording.

| Step | Check | Category | Verification method |
|---|---|---|---|
| 1 | Defined term status | Constraint | Inspect `.suikou/defined.toml`; if an entry exists, adopt it and skip remaining steps |
| 2 | Candidate enumeration | — | Collect plausible options; intuition is permitted at this stage |
| 3 | Domain attestation | Constraint | Count occurrences in the reference corpus; discard candidates with no matches |
| 4 | Noun-verb compatibility | Constraint | Review the isolated collocation directly |
| 5 | Semantic specificity | Preference | Measure translation dispersion and favor the candidate that converges |
| 6 | Bodily imagery | Preference | Between equally specific candidates, favor the one with weaker physical imagery |
| 7 | Orthography | — | Count spelling variants in the reference corpus; default to the long vowel when counts do not decide |
| 8 | Glossary entry | — | Record the chosen term and supporting measurement in `glossary_ja.toml` |

Running constraints before preferences avoids spending effort ranking candidates that fail basic validity checks. A candidate rejected at step 4 returns the process to step 2, and replacing a verb requires repeating step 5.

### Step 3: reference corpus frequency

```sh
grep -c "根因" corpus/cache/pro_ja/*.md
```

Because the reference corpus consists of professional translations, its counts reflect vocabulary actually selected in published technical prose. Absence from the corpus indicates that the field does not use the term.

Counts exclude code blocks and inline code. Counting `走査` in the raw files gives 33, for example, and 11 once code is excluded.

Corpus lookup cannot compensate for a genre mismatch. The reference corpus contains API documentation and lacks normative or limit-setting statements, which prevented establishing a corpus-backed substitute for を置く (recorded in T19).

### Step 4: isolated collocation review

```sh
cargo run --release --features lindera-unidic --example collocation -- <human side> <AI side>
```

This command extracts noun-particle-verb triples via the morphological analyzer and outputs pairs that appear in the AI text but not in the human reference. Because no automated check determines valid collocations reliably, a human reviewer evaluates the reported pairs.

### Step 5: translation dispersion

```sh
plamo-translate server &
python research/glossary/narrow.py --ja2en 置く 配置する 設定する
python research/glossary/narrow.py --en2ja place configure deploy
```

Each translation direction measures a distinct property.

| Direction | Property measured | Use case |
|---|---|---|
| `--ja2en` | Number of English translations produced from one Japanese term | Gauging the semantic breadth of a Japanese term |
| `--en2ja` | Number of Japanese translations produced from one English term | Selecting a single standard Japanese equivalent |

Each candidate is inserted into a minimal sentence frame rather than a full corpus sentence, because real corpus context introduces domain-specific subject matter that prevents controlled measurement.

| Word | Convergence | Translation |
|---|---|---|
| 配置する | 100% | place×6 |
| 作成する | 100% | create×6 |
| 作る | 83% | create×5 make×1 |
| 置く | 67% | place×4 set×1 establish×1 |
| 設定する | 67% | set×4 configure×2 |

Because 置く and 設定する show identical breadth, substituting one for the other does not reduce ambiguity; 配置する provides the narrower choice. Prior to this tool, earlier recommendations had proposed replacing one broad verb with another equally broad verb.

Measurement is impossible when a candidate's translation collides with a noun already present in the frame. Because `configure` translates to 設定 and the frame 設定を already contains that noun, the tool reports an unmeasurable case instead of outputting a score.

### Step 6: fainter physical imagery

When two candidates are equally specific, choose the term with weaker bodily imagery. **Expressions evoking physical movement are a strong marker of AI-generated text.** Technical documentation describes mechanisms rather than physical manipulation of objects.

| Avoid | Prefer |
|---|---|
| 外す | 除外する |
| 落とす | 除去する |
| 拾う | 検出する |
| 寄せる | 統一する |
| 突き合わせる | 照合する |

This repository contained the left-column verbs at 8 to 32 times their frequency in the reference corpus; for example, `外す` appeared at 0.06 per 10,000 characters in the reference corpus versus 1.90 here.

The `register/rare-wago` rule cannot flag these verbs because they still occur occasionally in the reference corpus and the rule's minimum threshold is 128 times the reference rate. Detection therefore requires a preference rule, enforced by `glossary/variant`, rather than a frequency check. The same criterion applies to verbs not listed in the table: check whether the word evokes a hand or body movement.

### Avoiding over-correction

Terms are never replaced solely to reduce the kanji ratio. Standard technical Japanese words such as `確認`, `使用`, `停止`, and `動作` belong in technical prose and remain untouched; D-27 documents the regression caused when they were replaced.

Content-free formal expressions such as `多角的` are a separate case and warrant revision. When particles have been omitted to concatenate Sino-Japanese words consecutively, keep those words intact and restore the missing particles and verbs.

### Step 8: glossary recording

Finalized word choices are recorded in `crates/suikou-core/data/glossary_ja.toml` together with the supporting measurement. Running `research/glossary/build_glossary.py` regenerates the portable glossary outputs under `glossary/`.

Orthographic rules are maintained separately from terminology choices because each relies on a different authority.

### Why repetition is not evidence

Step 3 evaluates whether a technical writer in the field would select a term in a specification or procedure, not merely whether the term is intelligible in conversation.

Repeated occurrences within the same document or across this repository do not validate a term. Because AI-generated documents reproduce vocabulary across subsequent drafts, internal repetition fails to demonstrate established domain usage, and that limitation applies to this repository's model-authored documentation.

Automated statistics cannot resolve the collocation candidates flagged in step 4. Corpus-based ranking across 32,822 verbs reaches 80% accuracy only within roughly the top 600 candidates (Nakano and Tomiura, 2011), so human judgment remains necessary (recorded in T19).

## Authoring a README

### Defining the subject in the lead

An analysis of 240 READMEs from prominent open-source projects showed that document structure is defined primarily by the opening lead paragraph rather than by section headings.

| Metric | Measurement |
|---|---|
| Presence of a lead paragraph | 78% |
| Lead paragraphs within 300 characters | 83% |
| Median lead length | 121 characters |

State what the project is within 300 characters, placing the project name as the grammatical subject.

```markdown
# suikou

suikou is a linter for technical documentation. It handles Japanese and English.
```

Do not open with background, intent, or history. Across 831 lead paragraphs sampled from READMEs, Rust RFCs, ADRs, and the reference corpus, these openings appeared zero times; `structure/lead-opener` flags them.

### Optional section headings

Even the most frequent section, installation, appears in only 62% of the surveyed READMEs. Accordingly, the `readme` doctype mandates only the lead paragraph and requires no specific headings.

A README still answers standard reader questions, which `suikou plot README.md --doctype readme` outlines.

| Section | Question |
|---|---|
| What it is | What is the project in one sentence? |
| Install | How do users install it? |
| Usage | What is the minimal way to run it? |
| Documentation | Where is detailed documentation located? |
| Contributing | How can contributors participate? |
| License | Under what license terms is it distributed? |

### Per-doctype formality thresholds

A single threshold configuration does not fit both READMEs and reference pages. Measured running prose accounts for 17% of a README, 43% of a reference document, and 54% of a Rust RFC.

Per-doctype overrides are configured in `.suikou/profile.toml`.

```toml
[doctype.readme]
reason = "Agreed with the user: an entry point is mostly lists"
rules = ["structure/long-paragraph"]

[doctype.readme.thresholds."ja.kango_ratio"]
value = 0.65
```

Including a `reason` field is effectively mandatory, as an automated test verifies that every built-in override specifies one. Any threshold relaxation must reflect an explicit agreement with the user rather than an independent adjustment.

Formality shifts do not move uniformly in a single direction. Japanese READMEs exhibit a higher Sino-Japanese proportion than the reference corpus (0.62 versus 0.52), so relaxing every metric uniformly would be incorrect; each metric must be evaluated individually (see D-41).

### Excluding author notes

Work-in-progress status, empirical observations from testing, and unresolved defects do not belong in a README because readers do not need internal tracking notes.

According to Diátaxis, most documentation failures arise when a single document attempts to satisfy multiple distinct needs simultaneously. Personal working notes and a README serve separate purposes.

Each category of information belongs in its designated location.

| Content | Destination |
|---|---|
| Design trade-offs that could have been decided either way | `docs/content/*/decisions.md` |
| Unverified figures or deferred options | `TASKS.md` |
| Detailed explanations | `docs/content/` |

Lexical rules cannot reliably exclude author notes. Terms such as `currently` and `TODO` also appear in prominent open-source READMEs — 45 of the 240 surveyed projects contain `currently` — leaving no empirical basis for banning them. Only the opening structure can be validated reliably, as documented in D-39.

## Authoring rules

Documentation in this repository adheres to the same rules that suikou checks. Besides the guidance on sentences and terminology, it follows these conventions.

- Precede every bullet list with a complete sentence that does not connect grammatically to the list items.
- Omit item counts from surrounding prose.
- Omit sequential numbers from section headings.
- Avoid time-dependent expressions unless qualified by a specific year or version.
- Avoid bare metaphors; use an explicit simile or a concrete example instead.
- Do not repeat rare native Japanese words avoided in professional technical writing.
- Limit each paragraph to a single claim, and split any paragraph exceeding six sentences.
- Write each section to answer the question implied by its heading.
- Call one thing by the same name throughout; a reader cannot tell from the words alone that two of them denote the same thing.

The same-name rule corresponds to `ja.mattr100` and the point-back rule to `ja.demonstrative_per_1k`, and `suikou brief` emits both. A page that calls one value a threshold in one section and a cutoff in the next, for example, asks the reader to decide whether those are the same quantity. Metric names themselves stay out of `brief`'s output: D-10 settled that vocabulary and sentence-structure metrics do not belong in a pre-generation instruction, and instructing a concrete behaviour that moves a metric is consistent with that decision.

### Sources and work by others

Place references and citations at the end of the document or of the chapter. Give a link for every source that has one, because a list the reader cannot follow to the original does not establish anything. Where no URL exists, as for a book or a paid standard, identify the source by publisher and year. Separate first-hand sources from second-hand ones, and say so where the original was not read.

When work by others ships inside what you produce, give its origin, the name of its license and its copyright line. The ISC and MIT licenses make carrying the license text in every copy a condition, so naming the license alone does not satisfy them. Use the `notice` doctype for such a document.

The requirement on sources is not a check rule. It fires on 32.1% of the human documents that have a references section and would fail human writing; D-61 records the details.

### Figures

Follow `skills/figures/SKILL.md` for deciding on and drawing figures. To place a figure, pull the SVG in from `docs/figures/` with `--8<--` inside a `<figure>` element. CSS numbers the figures in order of appearance, so the number is never written in the prose.

## Working with PLaMo Translate

PLaMo Translate is an optional local translation model used when drafting documentation from scratch or verifying vocabulary choices.

### Choosing a model size

| Hardware constraint | Model | Rationale |
|---|---|---|
| 8 GB of VRAM or less, or no GPU | `plamo-3-translate-2b` at Q4_K_M, 1.81 GB | Default on Linux; starts rapidly and is adequate for sentence-level checks |
| 12 GB of VRAM or more | `plamo-2-translate` 10B at Q4, about 6.2 GB | Capable of paragraph-level translation |

### Scope of each model size

The 2B model is restricted to individual words and sentences and is never used to rewrite paragraphs or entire documents. The 10B model handles paragraph-level text, though its startup latency warrants running the resident server.

Raw translation output from either model is never copied directly into documentation. In one test, the model translated `lint` as `糸くず` (fabric fuzz); consult the model solely to observe its word choice.

### Execution setup

```sh
export PLAMO_TRANSLATE_CLI_LLAMA_SERVER=<path to llama-server>
plamo-translate server &
plamo-translate --from English --to Japanese --input "..."
```

An individual invocation takes 5.1 seconds without the resident server versus 1.3 seconds with it, so start the server first when querying multiple words in a batch.

`llama-server` requires build b11960 or higher. Prebuilt binaries depend on glibc 2.38, so on an older system it is compiled from source.
