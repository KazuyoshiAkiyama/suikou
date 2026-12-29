---
title: "Design"
doctype: "design"
---

This system is a layered linter and harness that removes AI-generated style patterns from Japanese and English technical documentation and improves maintainability.

This page follows the rules it defines. Those rules include the following.

- A complete sentence precedes every list (`We handle three things:` → `We handle the following.`)
- The prose never states how many items a list holds (`the three points below` → `the points below`)
- Metaphors are replaced by similes or worked examples (`this layer is the heart` → `this layer works like a heart`)

## Motivation

Generative AI introduces habits into technical documentation that extend beyond individual word choices. Generated prose frequently relies on metaphor and indirect phrasing, repeats identical sentence endings, connects clauses awkwardly, and adds excessive detail that complicates maintenance.

Consider a section built entirely out of bullet points. Each item may be correct, yet nothing in the text says how the items relate to one another, so the reader has to work that out alone. Existing tools check only word lists or notation rules and miss this kind of absence.

The same absence shows in how topics move. AI prose sets up a topic, closes the sentence at once, and opens the next sentence on a different topic, so each sentence is correct on its own while the thinking never advances from one sentence to the next. Human writing keeps one subject in view and develops it.

Put another way, what has to be detected is not a word but whether a reader can follow the line of thought.

## Scope

This tool targets technical documentation and technical writing. Because what qualifies as good prose depends on context, reliable rules require a clearly bounded domain. Metaphor, for example, is the heart of a novel and a hazard in a procedure; one detector cannot serve both.

The supported languages are Japanese and English. Style rules rely on per-language empirical measurements, whereas structural rules apply to both languages.

## Non-goals

Fiction, advertising copy, and social media posts are outside the scope because appropriate style rules vary by genre.

Automatic rewriting is also outside the scope. The tool reports issue locations and document-level guidance while leaving edits to the author, because mechanical substitution corrupted sentence meaning multiple times in this repository's own documentation.

Factual verification is outside the scope as well. Style and structure can be measured against a corpus, whereas the truth of a technical claim cannot.

## Japanese-language background

The rules in this chapter rest on properties of Japanese. For a reader who does not know the linguistic terms, what follows covers exactly the part they rest on.

The property everything else follows from is that Japanese puts no space between words. English splits with `text.split(' ')`; Japanese does not. A morphological analyser does the splitting instead. It works like a lexer: it cuts the string into words and returns, for each one, its part of speech, its dictionary form and its origin.

<figure class="en">
--8<-- "en/tokenize.drawio.svg"
<figcaption>Splitting into morphemes, and word origin. The input is one string and the output is a sequence of words. The coloured words are kango, and the kango ratio is their share. Particles and commas are not content words, so they stay out of the denominator.</figcaption>
</figure>

### Word origin

Japanese words divide by where they came from: wago (native), kango (Sino-Japanese) and gairaigo (borrowed). The split carries the kind of difference English has between `get` (Germanic) and `obtain` (Latinate).

> The same action in three origins.
>
> `値を落とす` (wago) / `値を除去する` (kango) / `値をドロップする` (gairaigo)
>
> Technical writing takes the kango or the borrowed form. Wago evokes a physical action, which is too coarse for describing a process.

Origin comes from the dictionary as a feature, so nothing is inferred. The kango ratio of D7 counts that feature.

### The conjunctive form

One inflected form lets a verb carry on into the next clause instead of ending the sentence. It is called the conjunctive form, and it does the work that a participial clause or `and` does in English.

> Two clauses joined by the form.
>
> `設定を読み、検査する。`
>
> Cut at the period and there are two sentences.
>
> `設定を読む。検査する。`
>
> The cut drops the relation. The original said the reading came before the check; split in two, the reader cannot recover that from the text. A word puts it back.
>
> `設定を読んだ後に検査する。`

<figure class="en">
--8<-- "en/renyo.drawio.svg"
<figcaption>What happens after the conjunctive form is cut. A period alone drops the relation between the two sentences. Put it back with 場合は for a condition, ために for a purpose, によって for a means. Words of this kind are called relation words.</figcaption>
</figure>

The density of the form is measured as D3. A sentence carrying too many of them is a candidate for cutting. Cut without putting a relation word back, though, and the reader loses something.

### Noun-phrase headings

A heading ends in one of two ways: as a noun phrase, or with a verb. The difference is the one between `Installation` and `Install it`.

> Noun-phrase ending, used in reference and design documents.
>
> `## Threshold calibration from measured values`
>
> Verb ending, used in procedures and work logs.
>
> `## Calibrate the thresholds`

The doctype fixes which form a chapter title takes. It is not a free choice.

### Demonstratives

`この`, `その` and `これら` point back at something already named, as `this` and `that` do in English.

> A paragraph opening that restates the noun.
>
> `閾値の較正は Tukey の外れ値境界を使う。閾値の較正はサンプルが少ないと破綻する。`
>
> The same opening pointing back instead.
>
> `閾値の較正は Tukey の外れ値境界を使う。この較正はサンプルが少ないと破綻する。`

A document with a low density of these is repeating its nouns. It leaves the reader no handle for carrying the previous sentence forward.

## Primary constraint

The tool does not evaluate one layer at a time or ask a model to fix separate reports across multiple rounds. To limit token consumption, a single run outputs findings from every layer so that one editing pass can resolve the entire report.

## Empirical basis of the design

Every rule derives from corpus measurements or a published standard rather than intuition. Intuitive assumptions about prose style fail most of the time once tested empirically. For example, the claim that AI sentences are uniform in length is widely repeated, yet the coefficient of variation of sentence length could not be told apart from human translation. Translationese research and studies of AI-generated text reached this conclusion independently.

<figure class="en">
--8<-- "en/rule-gate.drawio.svg"
<figcaption>Deciding whether a rule ships. A candidate is not adopted at the point of being thought of: it is run against 693 documents of human writing, and a candidate that fires on them is dropped. Rejected metrics are recorded with their reason in a list that forbids reintroduction.</figcaption>
</figure>

A metric is adopted only where the human range and the AI range lie apart. Where the two overlap, no threshold spares human writing.

<figure class="en">
--8<-- "en/threshold.drawio.svg"
<figcaption>Where the threshold sits: between the upper end of human writing and the lower end of AI writing. The example is lexical diversity.</figcaption>
</figure>

### Human reference corpus

The Japanese reference corpus combines original writing and translations. Native samples come from two books by kaityo256 and the future-architect coding standards, while translated samples come from the Japanese Kubernetes site, the Japanese Vue site, and the ja_JP directory of the Linux kernel.

The English reference corpus comprises the Linux kernel documentation, gcc, the Rust Book, Django, Google eng-practices, the AWS S3 user guide, and the AWS CloudFormation user guide.

### AI sample corpus

The AI corpus contains 232 documents produced by four models: Claude, Gemini, ChatGPT, and Grok. Experimental conditions crossed two languages, three prompt types covering explanation, procedure, and design rationale, three Japanese registers, and the presence or absence of an instruction suppressing formatting.

Every condition began in a fresh chat session with memory and custom instructions turned off.

### Validated metrics

| Metric | Human | AI | Language |
|---|---|---|---|
| renyo over te-form | 1.79–2.00 | 3.62–15.94 | ja |
| Topic shift | 0.208–0.257 | 0.311 | ja |
| MATTR100 | 0.559–0.581 | 0.629–0.665 | ja |
| MATTR100 | 0.58–0.69 | 0.72–0.82 | en |
| Prose ratio | 0.816–0.847 | 0.480–0.711 | ja |
| Prose ratio | 0.66–0.97 | 0.31–0.56 | en |
| Kango ratio | 0.326–0.397 | 0.455–0.519 | ja |
| Kanji ratio | 0.220–0.307 | 0.343–0.394 | ja |
| Demonstratives per 1k | 5.685–6.469 | 1.380–3.388 | ja |
| Formal nouns per 1k | 11.095–11.163 | 4.990–6.953 | ja |
| List ratio | 0.159–0.172 | 0.322–0.433 | ja |
| Simile markers per 1k | 0.84–2.54 | 0.00–0.60 | en |

Among all evaluated features, the ratio of renyo to te-form separates human and AI writing most clearly. The te-form aligns more closely with spoken Japanese and integrates clauses into a unified statement, whereas the renyo form belongs to written style and coordinates clauses side by side; AI strongly favors the renyo form. This pattern corresponds to the excess of participial clauses noted in English, and Minami's subordinate-clause hierarchy links the two languages.

Topic shift measures the link between sentences directly. Among the second and later sentences of a paragraph that state a topic, it counts the share whose topic has no link to the previous sentence. Human documents have a median of 0.208 to 0.257 against 0.311 for AI documents, because AI prose keeps promoting subjects that the previous sentence never mentioned.

Demonstratives and formal nouns require careful handling because AI generates **fewer** of them than human authors do. A finding about absent elements cannot be attached to a specific source position.

### Rejected metrics

The coefficient of variation of sentence length could not be distinguished from translated Japanese. Loanword ratio, the construction pairing a sahen noun with `を` and `する`, and comma density all overlapped with the human range.

In English, participial clauses and nominalization overlapped with the human range as well. The 5.3 effect size reported in prior work did not replicate under this setup, likely due to experimental design: earlier studies supplied human text and requested a continuation, whereas this evaluation requested complete documents written from scratch. **Effect sizes from earlier studies must not be transferred across different tasks.**

Commas differ in use rather than in density. Human documents place most commas directly after the topic, whereas AI documents place them after a renyo form. Because the difference also moves with the document type, it is not a metric of its own; the renyo metrics and topic shift carry that role instead. D-63 in the decision record has the details.

The hypothesis that more relation words make prose shorter did not hold either. Across 596 human documents, those with many relation words and those with few had median sentence lengths of 49.0 and 49.5 characters. What these words provide is not brevity but a relation the reader can see.

### Formatting suppression experiment

When models were instructed to write strictly in prose without lists, bold styling, or headings, formatting artifacts disappeared completely. Bold markup, lists, headings, and em dashes all dropped to zero.

Vocabulary and sentence structure remained unchanged. Comparing Claude's polite Japanese register with and without formatting suppression, MATTR moved from 0.642 to 0.650 and renyo moved from 5.31 to 4.83, both within the margin of error.

This result determines how responsibilities divide across layers. Prompt instructions can eliminate the formatting layer alone, whereas vocabulary and sentence structure must be enforced by a linter.

### Variation across models

Formatting behavior is dominated by model-specific habits. Em dashes occurred at 10.32 per thousand words for Claude versus zero for Gemini, while bold styling occurred at 95.4 per thousand words for Gemini versus zero for Grok in Japanese.

By contrast, MATTR, the renyo ratio, formal nouns, and demonstratives shifted in the same direction across all four models. **Only metrics showing this cross-model consistency belong in threshold-based rules.**

### Variation across registers

Plain and polite Japanese registers were compared on the explanation prompt with Claude and Grok to test whether register alters metric values.

| Metric | Claude plain/polite | Grok plain/polite |
|---|---|---|
| MATTR | 0.652 / 0.657 | 0.624 / 0.620 |
| Renyo | 5.12 / 5.31 | 5.33 / 3.27 |
| Prose ratio | 0.618 / 0.371 | 0.915 / 0.922 |
| Formal nouns | 7.68 / 3.03 | 4.37 / 7.24 |

The direction of change disagrees between the models, showing no systematic register effect beyond inter-model variation. **Thresholds do not need separate values per register.** Register detection is used solely to determine whether register-dependent rules apply.

### Variation across document types

The requested document type has a substantial effect on metric values, far exceeding the effect of register and approaching the size of the difference between AI and human writing.

| Metric | Explanation | Procedure | Rationale | Human native |
|---|---|---|---|---|
| Renyo per 1k | 3.83 | 7.69 | 4.90 | 2.71 |
| Kango ratio | 0.435 | 0.498 | 0.523 | 0.397 |
| Formal nouns per 1k | 4.63 | 8.11 | 4.00 | 11.16 |
| Demonstratives per 1k | 3.25 | 0.22 | 1.27 | 6.47 |
| Prose ratio | 0.526 | 0.345 | 0.507 | 0.847 |

Even in the worst-case document type, renyo, demonstratives, MATTR, and prose ratio remain distinct from the human range.

Formal nouns and kango ratio are more sensitive to document type. Formal nouns reach 8.11 in procedures, which left almost no margin below the first threshold of 8.5, while kango ratio reaches 0.435 in explanations, close to the 0.397 native human value. Both metrics require either per-type thresholds or a lower severity level. The formal noun threshold was later changed to 5.0 after the distribution of each document was measured.

### Effect of generation order

Because generating eight pieces from a single prompt could introduce drift, values were centered within each condition and correlated against generation rank. Every structural metric correlated near zero, confirming that style did not drift.

Only kango ratio showed a notable correlation at +0.405. Because generation rank and subject matter co-varied in this design, that correlation reflects topic effects rather than ordering drift, consistent with the document-type sensitivity noted above.

### What instructions move, and what they do not

Some metrics respond to instructions given before writing; others hold still whatever the wording.

<figure class="en">
--8<-- "en/moved.drawio.svg"
<figcaption>What instructions move and what they do not. The choice of words moves. The kango ratio and the length of a sentence do not, and both come from the same cause: subordinate clauses are not built.</figcaption>
</figure>

Word choice moves: three kango handed over in the instruction fell from 14 occurrences to 1 across 15 documents. Relation words rose from 8.5% to 10.5% from the second sentence of a paragraph onward. The kango ratio, by contrast, shifted only from 0.5135 to 0.5000, and sentence length stayed at 25 to 27 characters. D-54 and D-56 record the measurements.

### Compliance with maintainability instructions

Maintainability rules were added to prompts to measure model compliance. Testing compared a short instruction of two sentences against a detailed instruction enumerating each rule.

| | Condition | M1 rate | M5 mixed | M6 per 1k | M7 per 1k |
|---|---|---|---|---|---|
| EN Grok | none | 0.63 | 0.05 | 0.59 | 0.20 |
| EN Grok | short | 0.00 | 0.00 | 0.44 | 0.00 |
| JA Grok | none | 0.06 | 0.14 | 0.44 | 0.15 |
| JA Grok | short | 0.00 | 0.00 | 0.37 | 0.00 |
| JA Grok | detailed | 0.00 | 0.00 | 0.00 | 0.00 |
| EN Claude | none | — | 0.04 | 0.72 | 0.00 |
| EN Claude | short | 0.00 | 0.00 | 0.32 | 0.00 |
| EN Claude | detailed | 0.00 | 0.00 | 0.00 | 0.00 |

Structural rules—list lead-ins, parallel list items, and avoiding trailing enumerations—reached full compliance under the short instruction. In contrast, violations of the lexical rule against time-dependent words only halved under the short instruction and dropped to zero only under the detailed instruction.

Declaring item counts, numbering headings, and hand-numbering list items rarely occurred even without prompt guidance. Those three rules do not belong in the pre-generation prompt layer.

Without instructions, Claude omitted list lead-ins entirely. Across 24 list blocks, every preceding line was a heading or another list item; this represents an absent lead-in rather than a malformed one and matches its 0.150 prose ratio.

Maintainability instructions also improved document-level metrics as a secondary effect.

| Metric | Claude, none | Short | Human native |
|---|---|---|---|
| Prose ratio | 0.150 | 0.702 | 0.847 |
| List ratio | 0.633 | 0.273 | 0.172 |
| Formal nouns per 1k | 2.75 | 8.11 | 11.16 |

Requiring list lead-ins induced connecting prose, moving both prose ratio and list ratio toward human baselines. Renyo and demonstratives, however, did not improve.

The short instruction also reduced output length. Grok output fell from 13629 characters to 8010 in Japanese and from 5053 words to 2260 in English, whereas the detailed instruction did not cause this reduction.

## Detection categories

What a check reads changes with the kind of check.

<figure class="en">
--8<-- "en/targets.drawio.svg"
<figcaption>Separating what each check reads. Vocabulary metrics read prose and lists alike, sentence metrics read prose alone, and heading rules read only the headings.</figcaption>
</figure>

Vocabulary metrics include the lists because some writers put most of their output into them. Restricted to prose, such a document would lose over 80% of its body.

Tool findings divide into binary checks evaluated at the sentence or line level, which report exact positions, and document-wide metrics computed across the full text, which carry no positions. Most document-wide findings identify an absence of expected elements and therefore have no single line to point to.

### D group: document-wide metrics

| ID | Target | Language | Threshold | Preventable | Severity | Stability |
|---|---|---|---|---|---|---|
| D1 | High MATTR | ja, en | ja >0.62 / en >0.71 | Partly | warning | High |
| D2 | Low prose ratio | ja, en | ja <0.50 / en <0.65 | Yes | warning | High |
| D3 | Renyo over te-form | ja | >3.0 | No | warning | High |
| D4 | Renyo density | ja | >4.0 per 1k | No | warning | High |
| D5 | Scarce formal nouns | ja | <5.0 per 1k | Yes | info | Low |
| D6 | Scarce demonstratives | ja | <1.5 per 1k | No | warning | High |
| D7 | High kango ratio | ja | >0.42 | No | info | Low |
| D8 | High list ratio | ja | >0.50 | Yes | warning | Medium |
| D9 | Scarce simile markers | en | <0.8 per 1k | No | warning | Medium |
| D10 | Topic unlinked to the previous sentence | ja | >0.40 | No | warning | High |

Every threshold is placed between the upper bound of the human range and the lower bound of the AI range.

Stability reflects how reliably a metric remains separated across different document types. Because D5 and D7 vary with genre and subject and nearly intersect the human range in worst cases, both remain at info severity until per-type human baselines are established. Once those baselines exist, both promote to warning.

### M group: maintainability rules

| ID | Target | Shape | Standard |
|---|---|---|---|
| M1 | Lead-in binds grammatically to list items | Binary | Google developer documentation style guide |
| M2 | Prose declares the count of list items | Binary | Google developer documentation style guide |
| M3 | Heading includes a section number | Binary | Google developer documentation style guide |
| M4 | List item includes a hand-written number | Binary | Google developer documentation style guide |
| M5 | List items lack parallel structure | Binary | Google developer documentation style guide |
| M6 | Word depends on a point in time | Binary | Google timeless documentation |
| M7 | Trailing enumeration | Binary | Google timeless documentation |

M-group rules target document maintainability rather than AI-specific style. The rule against stating the number of items in prose, for example, keeps the text from going wrong when an item is added, and that has nothing to do with whether a person or a model wrote it. Because these issues predate generative AI, the rules do not become obsolete as models change.

This layer must never be calibrated to corpus averages. Among the reference corpora, only the AWS S3 user guide writes list lead-ins properly, whereas the Linux kernel contains 105 incomplete lead-ins against 16 complete ones. Matching the human average would render this layer ineffective.

### Structure rules

Structure rules check a document against its declared type: which sections exist, what order they come in, and how paragraphs are bounded. Types are divided by what the reader is trying to do, so that `design` covers a proposal and its design, `howto` covers a procedure, and `reference` covers definitions. `suikou doctype` prints the list of types and the questions that select one.

| Rule | What it detects | Severity |
|---|---|---|
| `structure/missing-section` | A section the type requires has no matching heading | error |
| `structure/section-order` | Sections are not in the order the type recommends | warning |
| `structure/long-paragraph` | A paragraph runs past six sentences | warning |
| `structure/lead-opener` | The lead opens with a generality, the author's history, or a statement of purpose | warning |
| `structure/work-note` | The author's working notes appear in a document meant for readers | warning |
| `structure/plot-mismatch` | The headings differ from the plot written before drafting | warning |

Structure rules do not depend on the language, because section layout and paragraph boundaries are properties of the document's logic rather than of its vocabulary. Measurement agrees: paragraphs of seven or more sentences make up 0.27% of professional English documents and 0.59% of professional Japanese ones, the same order of magnitude across languages.

A document that declares no type receives no type-dependent rule, so that an undeclared document never starts failing because a rule was added later.

### N group: conventional rules rarely triggered by AI

This group comprises nominal sentence endings, the sahen verb construction, three identical sentence endings in a row, and the metaphor word list. Although AI rarely triggers them in practice, they remain useful when editing human documentation and are retained at a lower severity.

A metaphor word list loses effectiveness immediately upon publication. After delve, intricate, and realm were widely noted in early 2024, their frequency dropped right away. A fixed word list must never serve as the sole detection mechanism.

### A group: model-assisted judgments

Checks requiring semantic evaluation belong here: distinguishing live metaphors from dead ones, verifying whether a metaphor includes an explanation, judging whether excessive detail impairs maintainability, and checking terminology.

The linter flags candidate passages and stops there. All semantic judgment belongs to the harness.

## Architecture

The machinery divides into three layers by how strongly each one asks. Judging alone does not produce a good document: the aim is a first draft that is already sound, leaving the check to handle small corrections.

<figure class="en">
--8<-- "en/layers.drawio.svg"
<figcaption>One paragraph through three layers. Instructions given before writing can move the choice of words and sentences, but the prose-to-list ratio moves in a different direction for every instruction. Structure cannot be managed from instructions, so a layer that asks after writing and a layer that judges are both needed.</figcaption>
</figure>

| Layer | How strongly it asks | What it covers |
|---|---|---|
| `SKILL.md` | Optional | Word choice, the intent of a paragraph, the relation between sentences |
| hooks | Advised | Requirements with a known position but no ground for a verdict |
| `check` | Required | Requirements decidable as yes or no without consulting intent |

How strongly a layer asks matches the nature of what it asks for. Put a requirement that needs judgement into `check` as an error and human writing fails it. Put a requirement decidable as yes or no into the optional layer, conversely, and nobody follows it.

The requirement that the second and later sentences of a paragraph show their relation to the previous one sits in the hooks layer for this reason. Even in professional Japanese translation, 84% of two-sentence paragraphs carry no relation word, so treating the absence as a failure would fire on nearly all human writing. The hook therefore makes no verdict: it returns the positions of the paragraphs and prompts a check of their intent.

### Separation of responsibilities

Components divide according to who consumes the output.

<figure class="en">
--8<-- "en/boundary.drawio.svg"
<figcaption>Where the dictionary dependency stops. Rules and metrics see only the Morphology trait. The boundary exists so that a build without a dictionary can still exercise the core.</figcaption>
</figure>

For writers working in an editor there is a textlint preset. It covers the positional rules M1 to M7, where showing the exact location matters and incremental runs stay fast.

Agents and CI jobs invoke `suikou`, which handles the positional rules, the document-wide metrics, the unified report, and the size of the output together.

```
suikou
├─ Positional rules            M1 to M7, structure, register, glossary
├─ Document analyzer           D1 to D10
├─ Merge and build guidance
└─ Output: Markdown / JSON / MCP
```

`suikou` never starts textlint. The positional rules are implemented in Rust as well, so `check` runs every rule on a machine without Node.js. Because the two implementations are independent, golden tests confirm that they report the same number of findings for the same input.

### Implementation languages

Every validated metric can be implemented in pure Rust because lindera-unidic returns all UniDic features, including inflected form for D3 and word origin for D7.

Python was needed only for participial clauses, nominalization, modifier stacking, and dependency distance, every one of which was rejected.

Implementation therefore divides into a validated tier and an exploratory tier.

**The validated tier** is pure Rust and implements the D, M, and N groups. Compiling to a single binary handles repeated invocations from hooks.

**The exploratory tier** is Python and handles corpus calibration, candidate metric discovery, and threshold recalculation. It never enters the production path.

A metric moves from the exploratory tier to the validated tier only after validation confirms its reliability.

### Startup time

`suikou` is expected to be started from Claude Code hooks on every Write and Edit. Startup overhead dominates that usage, so a resident process would be needed if loading the dictionary were slow.

Measured in a release build, loading the embedded dictionary takes 0.7 milliseconds and `check` starts within a few milliseconds. On those numbers no resident process is provided. D-25 in the decision record has the details.

## CLI reference

| Command | Role |
|---|---|
| `suikou doctype` | Print the questions that select a document type, and the list of types |
| `suikou plot <path> --doctype T` | Write the plot into `.suikou/plans/` before drafting |
| `suikou brief [--doctype T] [--lang L]` | Print the guidance and constraints to read before writing |
| `suikou check <path>` | Output positional findings and document metrics together |
| `suikou hook post-tool-use` | Return, right after a write, the paragraphs whose intent should be checked |
| `suikou review <built> --content <dir>` | Serve a built site, resolve the comments placed on it to positions in the source, and record them |
| `suikou baseline <glob>` | Calibrate thresholds from a corpus and write a profile |
| `suikou terms <glob>` | Extract a glossary and allowlist from a set of documents |
| `suikou mcp` | Run as an MCP server |
| `suikou selftest` | Verify that the installed binary behaves as expected |

The `review` command serves a built site so that a reader can place comments on it in a browser. It never writes to the source. Comments land in `.suikou/review/<date-time>.toml`, and the edits are made by a generative model and a person.

```sh
suikou review docs/site --content docs/content   # serve
suikou review --list --content docs/content      # print the records with positions
```

Resolution runs in three stages: the URL identifies the source file, a run of lines unbroken by a blank line is matched to find the block, and the selected string is located within it to give the column. Where the position is not unique, the candidate line numbers are kept and the comment itself survives.

Text that changed since a base revision is shown in red. By default the base is the last commit, so uncommitted changes are highlighted, and `--since <rev>` picks another base. The comparison runs sentence by sentence rather than line by line, and where a similar sentence exists in the base only the part that differs turns red. Hovering over red text shows what stood there before, and a spot where text was only removed carries a mark that shows the removed text the same way. Figures are left alone, because a figure may use red as a colour that carries meaning.

Documents outside the documentation tree can be reviewed on the same page. A README or a `SKILL.md` is not published on the site, yet it is written for readers all the same. For the review only, a working tree is built that lines up symbolic links to those documents, and that tree is what gets served. `review` resolves each link to the real file, so the recorded path and the red highlighting refer to the original file. For Zensical, the script `skills/suikou/review_tree.py` creates the working tree, and the comment at the top of the script states how to use it.

`--list` resolves each position again from `quote` rather than trusting the stored line, because applying one comment shifts the lines after it. Records that have been applied move to `.suikou/review/done/`.

The `check` command accepts the main options listed below.

- `--format md|json|text` selects the output format, with md as the default.
- `--lang auto|ja|en` sets the target language, with auto as the default.
- `--profile oss|service|<path>` selects the threshold set, with oss as the default.
- `--budget <tokens>` caps the report size in tokens.
- `--quiet` suppresses output and returns only the exit code.
- `--fail-on error|warning` sets the lowest severity that returns a failing exit code, with error as the default.

By default the exit code is 1 only when an error is present and stays 0 while warnings remain. To judge pass or fail from the exit code, pass `--fail-on warning`, which returns 1 when at least one error or warning is present.

### Output of brief

brief emits only the requirements that measurement showed an instruction given before writing can move: formatting constraints, maintainability constraints, word choice, and relation words. Metrics that no instruction moves, such as MATTR and the kango ratio, are left out.

The formatting experiment showed that prompt instructions eliminate formatting artifacts completely while leaving vocabulary and syntax unchanged. Placing ineffective constraints in a prompt wastes tokens and risks over-correction.

With `--doctype`, the questions each section answers and the guidance on how to write come before the list of prohibitions, because prohibitions alone tell a writer what to avoid without settling what to write. For the design, decision, and overview types a section on showing the line of reasoning is added, asking for an example after an abstract claim and a restatement after a dense one. Its ground is a measurement of the share of relation words that introduce an example. Human technical writing contains such words at a substantial share, against 0.0% in AI writing. The table gives the shares.

| Writer | Share of relation words that introduce an example |
|---|---|
| Human (technical writing) | 8.5% to 19.6% |
| AI | 0.0% |

Maintainability instructions require different lengths depending on rule type. Structural rules are stated concisely, whereas time-dependent words must be listed explicitly. Rules that never trigger without prompting are excluded from brief.

| Rule | Treatment in brief |
|---|---|
| M1, list lead-in | One sentence |
| M5, parallel items | One sentence |
| M7, trailing enumeration | One sentence |
| M6, time-dependent words | List the forbidden words |
| M2, item count | Omitted |
| M3, numbered headings | Omitted |
| M4, hand-written numbers | Omitted |

Because a short instruction reduces output length, the detail level of brief can be selected to fit the task.

### Checking intent from the hook

Registering `suikou hook post-tool-use` under `PostToolUse` in `.claude/settings.json` returns, right after a Markdown file is written, the positions of the paragraphs that hold more than one sentence. `suikou hook config` prints the JSON to register.

The hook makes no verdict. It lists the paragraphs and prompts a check of whether each later sentence is a condition, a reason, a consequence, or an example with respect to the one before it. For document types meant to explain, it also prompts a check for places where an example or a restatement could be added. Only the range just written is covered: the hook looks for the `new_string` of `Edit` and the `content` of `Write` in the body and handles those lines alone.

## Output format

<figure class="en">
--8<-- "en/io.drawio.svg"
<figcaption>Input and two kinds of output. A finding with a position carries a line and a column, so only that spot needs editing. A finding about the whole document has no position, so it arrives as a direction to follow.</figcaption>
</figure>

### JSON

```json
{
  "docs/guide.md": {
    "document": [
      {
        "metric": "ja.renyo_te_ratio",
        "value": 15.94,
        "threshold": 3.0,
        "direction": "above",
        "severity": "warning",
        "guidance": "..."
      }
    ],
    "local": [
      {
        "rule_id": "maint/list-lead-in",
        "severity": "info",
        "message": "...",
        "positions": [{ "line": 12, "column": 1, "text": "..." }],
        "truncated": 0
      }
    ]
  }
}
```

### Markdown

```
## Guidance

(Built from the metrics that broke their threshold. Three to five lines. No raw numbers.)

## What to fix

### The lead-in binds to the items — maint/list-lead-in (6)

- L12 "Use the reload command to:"
- L45 ...
```

### Controlling token consumption

Minimizing token usage is the primary formatting constraint, so reports follow these output rules.

- Each rule explanation appears once per rule rather than repeating on every matching line.
- At most twenty locations appear per rule; any remaining occurrences appear only as a count.
- Metrics within their thresholds are omitted completely.
- Specifying `--budget` truncates the report according to severity order.

### Mapping metrics to guidance

Raw numerical values do not tell a model how to revise text. Being told that the renyo ratio is 5.3 settles no next action, whereas being told to split the clauses joined by a renyo form and restore the relation between them does. Every metric over its threshold is therefore turned into an editing instruction.

| Metric | Resulting instruction |
|---|---|
| D1, high MATTR | Refer to each concept with one consistent term instead of varying wording |
| D2, low prose ratio | Convert bullet lists back into continuous prose |
| D3 and D4, frequent renyo | Reduce renyo joins; where a sentence is split, restore the relation with a subordinate clause or a relation word |
| D5, few formal nouns | Replace nominalized kango with native phrasing |
| D6, few demonstratives | Connect paragraphs using demonstratives rather than repeating nouns |
| D7, high kango ratio | Use established loanwords; do not swap in native Japanese verbs |
| D8, excessive lists | Convert bullet lists back into continuous prose |
| D9, few simile markers | Mark comparisons explicitly as similes or examples |
| D10, topics shift without a link | Drop the topic to carry it over, or pick it up with a word from the previous sentence |

### Severity levels

| Severity | Scope | Rationale |
|---|---|---|
| error | Maintainability layer (M1 to M7) | Clear violation of an objective standard |
| warning | D metric exceeding its threshold; most structure, register, and glossary rules | Thresholds include margin and vary with context |
| info | Model-dependent metrics, word lists, exploratory metrics | Advisory; some entries lose relevance over time |

Maintainability takes precedence over AI style because maintainability violations break an explicit written standard, whereas AI style findings depend on statistical thresholds.

## Rule design

### Register detection

Plain and polite Japanese registers use different sentence endings, so certain rules must adapt to the active register.

Register detection runs per text block rather than once for an entire file. A single document can legitimately combine polite body prose with plain list items, making document-wide switching too coarse.

Metric thresholds do not vary by register. Comparisons between both registers revealed neither directional agreement across models nor any systematic difference. Register detection exists solely to determine whether register-specific rules apply.

Detection examines the final morpheme of each sentence. Setting `style: auto | desumasu | dearu` overrides automatic detection.

The following rules depend on the detected register.

- Noun-ending sentences are disallowed in prose and permitted inside list items.
- The word list for redundant sentence endings differs between plain and polite registers.

### List lead-ins (M1)

In Japanese, valid lead-ins take the form of either a complete sentence ending in a period or a noun followed by a colon. A lead-in ending in a renyo form, a particle, or a conjunctive particle attaches grammatically to the items beneath it, so inserting or removing an item breaks the sentence structure.

In English, the rule checks whether the lead-in contains expressions such as "the following", "as follows", "these", "below", or "steps". Although a strict syntactic rule would check for a finite verb, this lexical check alone separates the AWS S3 user guide (30 against 145) from the Linux kernel documentation (105 against 16).

### Metaphor checks

Standard technical terminology established within a domain is not treated as metaphor. Terms such as cache, tree, and handshake are domain vocabulary and are ignored by the rules.

The rules target unfamiliar metaphors introduced without explanation. Writing that a queue behaves like a conveyor belt explicitly marks a comparison, whereas calling the queue a conveyor belt does not. Among the 385 words compiled by Sakasegawa, figurative uses involving entrance, foundation, core, and boundary fall into this category, along with patterns involving carve, crush, step in, and dissolve. The 291 words identified by Kobak, as well as tapestry and amidst from Reinhart, also belong here.

Similes and worked examples are permitted under a single condition derived from the TYPO3 guide: a plain explanation must appear alongside the figure of speech.

No static allowlist ships with the tool. Instead, `suikou terms` generates the allowlist from the target project's own documents. Because terminology varies across projects, building the list locally prevents a fixed word list from becoming outdated.

### Topic shift (D10)

Topic shift is the share of sentences whose topic has no link to the previous sentence, among the second and later sentences of a paragraph that state a topic. The topic is the noun phrase directly before the first binding particle `は` or `も` in the sentence.

A topic counts as linked when its word appears in the previous sentence, or when it contains a word that points back, such as `この`, `その`, or `前者`. A sentence that states no topic is not counted: in Japanese a continuing topic is naturally omitted, and the omission shows that the link holds. Formal nouns such as `場合` and `とき` are not counted as topics either. They close a conditional clause rather than name a topic, and counting them raises the value on human writing too.

The threshold is 0.40, at which the metric fires on 4.2% of human documents and 35.7% of AI documents. It is not computed for a document with fewer than 20 such sentences, where a handful of cases would swing the ratio.

## Authoring harness

<figure class="en">
--8<-- "en/flow.drawio.svg"
<figcaption>How a document gets written. The structure is settled and approved first, then the prose follows. The check runs once, and the revision is done in one pass.</figcaption>
</figure>

### Separating draft notes from deliverables

A workspace convention keeps excessive detail out of finished documents.

```
docs/guide.md              The deliverable, which the linter covers
.suikou/notes/guide.md     The thinking, which the linter leaves alone
```

The skill directs the model to record considered options, rejected alternatives, uncertain values, supporting rationale, and measurement sources in the notes file. Only finalized content belongs in the deliverable.

This separation works in multiple ways. Giving the model a dedicated location for explanatory reasoning reduces its tendency to insert extraneous detail into the deliverable. Preserving the rationale beside the finished file also lets subsequent readers trace why a passage was written in a particular way.

Converting a writing restriction into a file-placement rule is the central principle of this design.

### Execution workflow

The authoring sequence proceeds as follows.

1. Choose the document type with `suikou doctype`.
2. Produce the plot with `suikou plot`, state the claim of each section in one line, and get it approved.
3. Read the output of `suikou brief`, then write the deliverable and its notes file.
4. Run `suikou check` once and review the combined report.
5. Apply all required edits in a single pass and verify with `suikou check --quiet --fail-on warning`.
6. When the user asks for it, have a person read it through `suikou review`, and apply the comments.

The structure is settled before the prose because a structural problem cannot be repaired by editing sentences. A document that lacks a required section, or that packs several claims into one paragraph, does not improve when its words are replaced.

No rule layer is checked and repaired in isolation. Positional diagnostics identify where edits are required, while guidance derived from document metrics specifies how to revise the text.

### Project glossary

Running `suikou terms` extracts domain terminology from the local documents and writes the results to `.suikou/terms.toml`.

Terms recorded in that file count as established vocabulary and are excluded from metaphor checks. Only figurative terms outside the glossary trigger reports.

Terminology is spread over files with different roles. Mixing material whose grounds differ in one file would make it impossible to tell later which entries rest on measurement and which are a project's own convention.

| File | Role | Rule that reports it |
|---|---|---|
| `.suikou/terms.toml` | Established domain terms, excluded from the metaphor and register checks | — |
| `.suikou/defined.toml` | Names the project has defined | `glossary/defined-name` |
| `.suikou/glossary.toml` | Spelling and preferred terms, adding to or cancelling the built-in glossary | `glossary/variant` |

Besides spelling, the built-in Japanese glossary covers native verbs that evoke a bodily motion and words whose meaning is broad. It offers `除外する` for `外す` and `検出する` for `拾う`, for example. The selection procedure and its measurements are in [Writing](writing.md).

## Repository structure

```
suikou/
├─ crates/suikou-core      The analyzer, on lindera-unidic and pulldown-cmark
├─ crates/suikou-cli       The CLI and the MCP server
├─ packages/               npm, holding the positional textlint rules
├─ skills/                 SKILL.md for suikou, ja-style, en-style, and figures
├─ docs/                   The Zensical documentation site
├─ research/               The exploratory tier in Python
└─ corpus/                 The measurements and the fetch script
```

Storing all components in one repository prevents the CLI output schema and the skill's expectations from diverging. Both change together in a single commit, enforced by golden-file tests.

This repository holds the canonical copy of the skill, which a dotfiles setup imports. Maintaining the authoritative copy inside dotfiles would allow it to fall out of sync with the CLI version.

### Package boundaries

There is one npm package, `textlint-rule-preset-tech-maintainability`. It contains M1 to M7 for both languages, and because it provides value independent of AI style checking, it can be used alone where `suikou` is not installed.

## Relationship to existing open-source tools

This table records a survey. None of these presets ships in this repository: there is no `.textlintrc` here, and the CLI never starts textlint. The one external process it starts is git, when `review` reads the base revision for highlighting changes. What the survey established is whether each preset can run beside this tool without overlapping it.

| Package | Can it run alongside | Rationale |
|---|---|---|
| textlint-rule-preset-ja-technical-writing | Yes | Covers notation and readability with no overlap |
| @textlint-ja/textlint-rule-preset-ai-writing | In part | Its rules for overstatement, mechanical bold formatting and list formatting do not overlap |
| p1ass/textlint-rule-preset-ai-words-ja | Yes | Acts as a word-list layer that loses effectiveness over time and never serves as the sole check |

D1 to D10 and M1 to M7 had no equivalent implementation when the survey was made, so they are implemented here. The table covers external presets, so they do not appear in it.

The table is for a reader who lists these in their own `.textlintrc`. The only npm package this repository publishes is `textlint-rule-preset-tech-maintainability`, whose sole dependency is `kuromojin`.

The `no-ai-colon-continuation` rule from the ai-writing preset is close in scope to M1. Whereas the former forbids placing a predicate before a colon, the latter checks whether the lead-in attaches grammatically to the list items. Because their goals differ, both rules coexist, though they may flag the same line simultaneously. The formatter merges duplicate findings reported on the same line.

Existing presets were tested against these layers and show no overlap. Although `textlint-rule-preset-ja-technical-writing` limits sentences to 100 characters, AI-generated prose averages 39.2 characters and does not trigger the rule. It also restricts sentences to three commas, whereas AI-generated prose averages 0.95 commas per sentence.

## Validation

### Implementation order and its reasons

Work started with the maintainability layer. Its rules are binary, require no thresholds, reference explicit standards, and remain useful outside AI style checking. A subsequent experiment demonstrated that instructions covering this layer achieve near-complete compliance and simultaneously improve document-level metrics, which made it the highest return on implementation effort.

The stable Japanese document metrics came next, covering D1, D2, D3, D4, and D6. Among these, the ratio of renyo to te-form separates texts most clearly and can be calculated directly from the inflected forms provided by lindera-unidic. D5 and D7 were implemented at info severity, and D10 was added later, after the measurements of how sentences connect.

Within the exploratory tier, `jametrics.py`, `enmetrics.py`, and `mcheck.py` act as reference implementations for the metrics. Golden tests verify that the Rust implementation outputs the same values.

### Firing rates on human writing

Rules are validated by their firing rate on the human corpus: the Linux kernel, gcc, the Rust Book, Django, AWS, the Japanese Kubernetes site, and the Japanese Vue site.

The D group should remain silent on the human corpus. A finding it reports there counts as a false positive, and the threshold or the definition is revisited. Topic shift is a case in point: its first implementation counted the end of a conditional clause as a topic, and removing that false positive narrowed the gap between AI and human writing from 1.24 times to 1.16 times. Skipping the step of reading the sentences that fired would turn a difference made by a bug into the ground for a rule.

The M group fires frequently even on human-authored documentation. Incomplete list lead-ins are prevalent in the Linux kernel documentation, and such findings represent legitimate opportunities for improvement rather than false positives.

### Settled decisions

Empirical measurements settled the following points, so none of them is reopened.

- Whether thresholds split by register. They do not; one baseline applies.
- Whether data collected from a single batched prompt is usable. It is.
- Whether maintainability instructions are followed. Structural rules hold under a concise instruction, while vocabulary rules need a detailed one.
- Whether document-wide metrics belong inside textlint. They do not; `suikou` owns them.
- Whether to run a resident process. No, because startup was measured in milliseconds.
- Which language to implement in. Rust, with Python restricted to calibration and exploratory search.
- Whether a shortage of relation words becomes a rule. No, because it fires on 84.0% of human decision records; it stays a prompt from the hook.

### Open issues

The native Japanese corpus leans toward expository books and draws on two sources only. Because document type substantially alters metric values, native Japanese procedural documentation has to be added. Promoting D5 and D7 to warning severity depends on that expansion.

The Japanese AWS and Google documentation is not hosted on GitHub, so adding it requires working out how to acquire it first. No counterpart of topic shift has been measured for English, which leaves English with fewer document metrics than Japanese.

## References

### Quantitative studies of AI prose

The design draws on the following quantitative studies of AI-generated text.

- Kobak et al., "Delving into LLM-assisted writing in biomedical publications through excess vocabulary", *Science Advances* 11(27) 2025. <https://doi.org/10.1126/sciadv.adt3813>. The preprint is at <https://arxiv.org/abs/2406.07016>.
- Reinhart et al., "Do LLMs write like humans? Variation in grammatical and rhetorical styles", *PNAS* 122(8) e2422455122, 2025. <https://doi.org/10.1073/pnas.2422455122>. The preprint is at <https://arxiv.org/abs/2410.16107>.
- Markey, Brown et al., "Dense and Disconnected: Analyzing the Sedimented Style of ChatGPT-Generated Text at Scale", *Written Communication* 41(4) 2024, pp. 571-600. <https://doi.org/10.1177/07410883241263528>
- Geng and Trotta, "Human-LLM Coevolution: Evidence from Academic Writing", *Findings of ACL* 2025, pp. 12689-12696. <https://aclanthology.org/2025.findings-acl.657>
- Zhang et al., "From Lists to Emojis: How Format Bias Affects Model Alignment", *ACL* 2025, pp. 26940-26961. <https://aclanthology.org/2025.acl-long.1308/>
- Freeburg, "The Last Fingerprint: How Markdown Training Shapes LLM Prose", arXiv:2603.27006, 2026. <https://arxiv.org/abs/2603.27006>
- Sakasegawa, "How engineering prose changed before and after generative AI: counting 70,000 Qiita articles", 2026. The URL is unconfirmed. `research/jametrics.py` reproduces its metrics.

Kobak et al. analyzed 15.1 million PubMed abstracts and found that the excess words in 2024 were mostly verbs, reversing the COVID-period pattern in which they were mostly nouns. The table gives the shares.

| Period | Part of speech | Share of excess words |
|---|---|---|
| 2024 | Verbs | 66 percent |
| 2024 | Adjectives | 14 percent |
| COVID period | Nouns | 79 percent |

Reinhart et al. compared texts across Biber's 66 features and demonstrated that instruction tuning drives the stylistic divergence, leaving base models closer to human writing. Markey et al. characterized the ChatGPT register as dense and disconnected.

Geng and Trotta showed that a word's usage frequency drops immediately after it is publicly called out. Zhang et al. demonstrated that preferences for lists and bold text are embedded in the reward model. Freeburg showed that formatting habits can be suppressed while the em dash persists in some models. Sakasegawa compared 70,000 Qiita articles before and after generative AI, representing the only quantitative study of its kind in Japanese.

### Style guides and standards

The maintainability rules draw on the following published style guides.

- The Google developer documentation style guide. <https://developers.google.com/style>
- The Microsoft Writing Style Guide. <https://learn.microsoft.com/en-us/style-guide/welcome/>
- The TYPO3 Community Language and Writing Guide. <https://docs.typo3.org/m/typo3/writing-guide/main/en-us/>
- The JTCA Japanese Style Guide, third edition, 2016. The catalogue record is at <https://ndlsearch.ndl.go.jp/books/R100000002-I023676704>. The text is sold in print and is not published online.

The Google guide informs the rules on lists, headings, timeless documentation, and inclusive documentation. The Microsoft guide informs the guidance on global communications. The TYPO3 guide provides the conditional rule permitting figures of speech.

### Linguistic literature

The Japanese linguistic analysis builds on the following works.

- Minami's hierarchy of subordinate clauses. *Gendai Nihongo no Kozo*, Taishukan, 1974.
- Nomura's four-way classification of kango bases.
- Ishiguro, *Bunsho wa Setsuzokushi de Kimaru*, Kobunsha, 2008.
- Honda, *Nihongo no Sakubun Gijutsu*, Asahi Shimbun, 1976.
- Meldrum, *Contemporary Translationese in Japanese Popular Literature*, University of Alberta, 2009. <https://era.library.ualberta.ca/items/cfca826d-ce2b-4d8d-9ac3-7470fd301de0>
- The Council for Cultural Affairs, "Koyobun Sakusei no Kangaekata", 7 January 2022. <https://www.bunka.go.jp/seisaku/bunkashingikai/kokugo/hokoku/pdf/93731901_01.pdf>

Takubo and Yoshimoto refined Minami's hierarchy into four levels. In Nomura's classification, class C enables the `を` and `する` construction. Ishiguro categorizes conjunctions into four kinds and ten classes. Honda defines principles for modifier ordering and comma placement. In Meldrum's study, pronouns were the only one of the four purported marks of translationese that held up. The Council's recommendation is the source of the rule against heavy use of conjunctive particles and the conjunctive form.

Books are identified by publisher and year, as no published text of them exists online.
