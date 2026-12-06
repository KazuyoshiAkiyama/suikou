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

Relation words should not lean on a single word. Chaining sentences with `そのため` alone flattens the flow. In human-written procedures, `例えば` makes up 15.1% of relation words, and no single word dominates. The following table gives the share of each word.

| Relation word | Share of relation words |
|---|---|
| `例えば` | 15.1% |
| `しかし` | 9.2% |
| `ただし` | 8.6% |

### Carrying the topic over

When a later sentence of a paragraph states a topic, that topic should link to the previous sentence. The link can be made in the following ways.

- Omit the topic. In Japanese, leaving a continuing topic unstated is the natural form.
- Pick it up with a word that appeared in the previous sentence.
- Use a word that points back, such as `これ`, `その`, or `前者`.

The form to avoid is a topic made of a word the previous sentence never used. In `閾値の較正は外れ値境界を使う。標本の数は少ない。` the topic of the second sentence appears nowhere in the first, so the reader has to supply the relation between the two. `この較正は標本が少ないと破綻する。` picks the topic up from the sentence before.

The share of sentences whose topic has no such link is 31.1% for AI documents, which is higher than for human documents. The following table gives both values.

| Documents | Share of sentences whose topic has no link to the previous sentence |
|---|---|
| Human documents (median) | 20.8% to 25.7% |
| AI documents | 31.1% |

AI prose sets up a topic, closes the sentence at once, and opens the next on a different topic, whereas human writing keeps one subject in view and develops it. `ja.topic_shift_ratio` reports a finding when the share exceeds 0.40.

### Examples and restatements along the line of reasoning

In types meant to explain, such as design, decision, and overview, write the route to the conclusion as well as the conclusion. Put a concrete example after an abstract claim, and a restatement in other words after a dense one.

The share of relation words that introduce an example is 0.0% in AI writing, which differs widely from human technical writing. The following table gives both values.

| Documents | Share of relation words that introduce an example |
|---|---|
| Human technical writing | 8.5% to 19.6% |
| AI writing | 0.0% |

AI documents state a claim and move on to the next, which leaves the reader unable to confirm what the claim refers to.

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

In human documents most commas come directly after the topic. The share reaches 30.3% in translation, which is higher than the share of commas after a renyo form. The following table gives the share by position of the comma.

| Documents | Position of the comma | Share |
|---|---|---|
| Translation | Directly after the topic | 30.3% |
| Procedures | Directly after the topic | 26.8% |
| Human documents | After a renyo form | 10.6% to 14.5% |

Prose should therefore not lean on chaining clauses with renyo forms. A run of sentences shaped like `設定を読み、検査し、結果を返す。` grows long without stating how its clauses relate. Rewrite such a sentence into a form that shows the relation, as in `設定を読んでから検査し、その結果を返す。`.

## Selecting terminology

A term in a technical document is chosen from how the field uses the term, not from the feel of the writer. Whether to write `読み手` or `読者`, for example, is not a matter of taste: the reference corpus has zero occurrences of the first term and thirteen of the second term, so the field uses only the second term.

### Fixed evaluation order

When the criteria are applied in whatever order they come to mind, the result is not stable. The order is therefore fixed, so that the same candidates lead to the same term no matter who applies the criteria.

First the **constraints** remove the candidates that do not qualify. Next the **preferences** rank the candidates that remain. Last, the **spelling** is fixed and the term is **recorded** with its evidence.

| Step | What to check | Kind | How |
|---|---|---|---|
| 1 | Is the term already defined? | Constraint | Look in `.suikou/defined.toml`. If the term is there, use that term and skip the later steps |
| 2 | List the candidates | — | List the candidates that come to mind. This is the only step where feel may be used |
| 3 | Does the field use the candidate? | Constraint | Count the occurrences in the reference corpus. Remove a candidate with zero occurrences |
| 4 | Do the noun and the verb go together? | Constraint | Extract only the pairs of a noun and a verb, and check the pairs |
| 5 | Is the meaning narrow enough? | Preference | Measure how the translations spread, and prefer the candidate whose translations converge |
| 6 | Does the candidate evoke a bodily motion? | Preference | Between candidates of the same narrowness, prefer the candidate that evokes a bodily motion less |
| 7 | Fix the spelling | — | Count the occurrences of each spelling in the reference corpus. When the counts do not decide, use the spelling with the long-vowel mark |
| 8 | Record the result | — | Write the term in `glossary_ja.toml` with its evidence |

The constraints come before the preferences so that a candidate is not ranked first and then removed by a constraint. When the pair in step 4 does not go together, return to step 2. When the verb changes, measure step 5 again.

### Step 3: reference corpus frequency

Count the occurrences in the reference corpus with the following command.

```sh
grep -c "根因" corpus/cache/pro_ja/*.md
```

The reference corpus consists of professional Japanese translations, so the corpus shows the terms that professional writers chose. A term with zero occurrences is therefore a term that the field does not write.

Leave out code blocks and inline code when you count. Counting `走査` in the raw files gives 33 occurrences, for example, and 11 occurrences once the code is left out.

This check does not work when the field of the reference corpus differs from the field of the document. The reference corpus consists mostly of API descriptions and has no sentences that state a norm or a limit. This is why the check could not find a replacement for `を置く`; T19 records the details.

### Step 4: isolated collocation review

Extract the pairs with the following command.

```sh
cargo run --release --features lindera-unidic --example collocation -- <human side> <AI side>
```

The command counts the pairs of a noun and a verb, and lists the pairs that occur in the AI documents and not in the human documents. Whether a pair goes together cannot be decided automatically, so a person checks each pair in the list.

### Step 5: translation dispersion

Measure how the translations spread with a translation model, using the following commands.

```sh
plamo-translate server &
python research/glossary/narrow.py --ja2en 置く 配置する 設定する
python research/glossary/narrow.py --en2ja place configure deploy
```

Each direction of translation measures a different thing.

| Direction | What it measures | Use |
|---|---|---|
| `--ja2en` | Into how many English words one Japanese word spreads | To learn how broad the meaning of the Japanese word is |
| `--en2ja` | Into how many Japanese words one English word spreads | To decide one Japanese translation |

The word is placed in a minimal sentence frame for the translation. A sentence from the corpus carries words of its own topic, and those words prevent an exact measurement.

The following table shows the measured results.

| Word | Convergence | Translations |
|---|---|---|
| 配置する | 100% | place×6 |
| 作成する | 100% | create×6 |
| 作る | 83% | create×5 make×1 |
| 置く | 67% | place×4 set×1 establish×1 |
| 設定する | 67% | set×4 configure×2 |

The results show that `置く` and `設定する` are equally broad. Replacing `置く` with `設定する` therefore does not remove the ambiguity; to narrow the meaning, choose `配置する`. A word chosen without the measurement replaces one broad word with another broad word.

The measurement does not work when the translation of the word is the same as a noun in the sentence frame. The translation of `configure`, `設定`, is the same as `設定を` in the frame, for example. In that case the script reports that the word cannot be measured and gives no number.

### Step 6: fainter physical imagery

Between candidates of the same narrowness, choose the candidate that evokes a bodily motion less. **Heavy use of words that evoke a bodily motion makes a document read as AI writing.** A technical document explains how a system works, not how a hand moves an object.

| Word to avoid | Word to use |
|---|---|
| 外す | 除外する |
| 落とす | 除去する |
| 拾う | 検出する |
| 寄せる | 統一する |
| 突き合わせる | 照合する |

The words to avoid occurred in this repository 8 to 32 times as often as in the reference corpus. `外す`, for example, occurred 0.06 times per ten thousand characters in the reference corpus and 1.90 times in this repository.

`register/rare-wago` does not detect these words. The words occur in the reference corpus too, though rarely, so they do not reach the lower bound of that rule, which is 128 times the reference frequency. The words are detected as preferred terms by `glossary/variant`.

Apply the same criterion to a word that is not in the table. When you are unsure, ask whether the word directly evokes a motion of the hand or the body.

### Avoiding over-correction

Do not change a term only to lower the share of kanji. Use an established Sino-Japanese word such as `確認`, `使用`, `停止`, or `動作` as it is; do not replace it with a native Japanese word. D-27 records this mistake.

A Sino-Japanese word that is only formal and carries little information, such as `多角的` or `包括的`, is a separate problem and is reviewed separately.

### Step 8: glossary recording

Record the chosen term in `crates/suikou-core/data/glossary_ja.toml` together with the measured values that are its evidence. Regenerate the general formats under `glossary/` with `research/glossary/build_glossary.py`.

The spelling rules and the term rules have different sources of evidence, so they are kept apart.

### Why repetition is not evidence

What step 3 checks is whether a writer in the field chooses the word when writing a specification or a procedure. It does not check whether the word is understood when spoken.

That a word is repeated in one document or in one repository is not evidence. The words of an AI document are carried into the next document as they are, so repetition does not show that the field uses the word. The documents in this repository are written by AI too, and this caution applies to them as well.

A suitable verb cannot be assigned to a pair from step 4 automatically. A statistical method that estimates candidates among 32,822 verbs reaches 80% accuracy only within about the top 600 verbs (Nakano and Tomiura, 2011). A person makes the final choice; T19 records the details.

## Authoring a README

### Defining the subject in the lead

A survey of the READMEs of 240 well-known open-source projects showed that what the READMEs have in common is the lead paragraph, not the headings.

| Measure | Value |
|---|---|
| READMEs with a lead paragraph | 78% |
| Of those, lead paragraphs within 300 characters | 83% |
| Median length of the lead paragraph, in characters | 121 |

In the lead paragraph, make the name of the subject the grammatical subject and state what the subject is, within 300 characters.

```markdown
# suikou

suikou is a linter for technical documents. It handles Japanese and English.
```

Do not open with the background, the purpose, or the history. Among 831 lead paragraphs from READMEs, Rust RFCs, ADRs, and the reference corpus, none opened in one of these ways. `structure/lead-opener` detects such an opening.

### Optional section headings

The only element that the `readme` document type requires is the lead paragraph. Even the most frequent section whose role can be told from its heading, the installation section, occurs in only 62% of the READMEs.

The headings are not required, but the questions of the reader are the same across READMEs. `suikou plot README.md --doctype readme` prints what the reader wants to know in each section.

| Section | What the reader wants to know |
|---|---|
| Overview | What is this? Can it be said in one sentence? |
| Installation | How is it installed? |
| Usage | What is the shortest way to use it? |
| Documentation | Where is the detail? |
| Contributing | How can a change be proposed? |
| License | Under what terms can it be used? |

### Per-doctype formality thresholds

Applying the same thresholds to a README and to a reference document is not appropriate. The share of prose differs widely, from 17% in READMEs to 54% in Rust RFCs. The following table gives the share for each document.

| Documents | Share of prose |
|---|---|
| READMEs | 17% |
| Reference documents | 43% |
| Rust RFCs | 54% |

Write the setting for each document type in `.suikou/profile.toml`.

```toml
[doctype.readme]
reason = "Agreed with the user. An entry-point document is made mostly of lists"
rules = ["structure/long-paragraph"]

[doctype.readme.thresholds."ja.kango_ratio"]
value = 0.65
```

Write the reason for the setting in `reason`. To relax a threshold, agree with the user first and record how the agreement was reached. Do not relax a threshold on your own judgement.

The difference between document types does not go in one direction. A Japanese README has a higher kango ratio than a reference document, 0.62 against 0.52. Do not relax every threshold at once; check the direction of the difference for each metric. D-41 records the details.

### Excluding author notes

Do not write the progress of the work, what a trial showed, or an open problem in a README. The reader does not need them.

Diátaxis makes the same point: many problems in technical documents come from one document trying to serve several needs at once. The notes of the author and a README serve different needs.

Put each kind of information in its own place.

| Kind of information | Place |
|---|---|
| How a design decision was reached | `docs/content/*/decisions.md` |
| A value whose evidence is not settled, or an option that was put aside | `TASKS.md` |
| A detailed explanation | `docs/content/` |

A single word cannot detect the notes of the author. `currently`, for example, occurs in 45 of the 240 READMEs of well-known projects. There is no evidence for forbidding the word, and the only thing that can be detected automatically is the opening of the lead paragraph. D-39 records the details.

## Authoring rules

Documentation in this repository adheres to the same rules that suikou checks. Besides the guidance on sentences and terminology, it follows these conventions.

- Precede every bullet list with a complete sentence that does not connect grammatically to the list items.
- Omit item counts from surrounding prose.
- Omit sequential numbers from section headings.
- Avoid time-dependent expressions unless qualified by a specific year or version, or unless the document states the date in parentheses at its beginning, at its end, or directly after the expression.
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
