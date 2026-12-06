---
title: "Metrics"
doctype: "reference"
---

This reference specifies the metric and rule definitions that the Rust implementation must satisfy. The Python code under `research/` serves as the reference implementation, and `tests/golden/` stores its expected outputs.

Because lindera and fugashi are different tokenizers, the two implementations are not required to produce identical numbers. Comparisons allow a tolerance margin, and any metric falling outside that margin is resolved case by case to decide which implementation is correct.

## Preprocessing

Processing order changes the output, so preprocessing runs the steps below in exact sequence.

1. Remove YAML front matter.
2. Remove fenced code blocks.
3. Remove Hugo shortcodes whose contents are code.
4. **Unescape backslash sequences**, converting `\.` back into `.`.
5. Remove HTML tags.
6. Classify lines into blocks.
7. Remove inline markup (links, code spans, and emphasis).

Fenced code blocks are identified by scanning line by line. Following CommonMark, a fence ends only on a line with the same delimiter character, at least as long as the opening delimiter, and with nothing following it. A longer fence can enclose a shorter one, so terminating on an inner fence would cause the remaining code to be parsed as prose.

The third step targets `highlight`, `mermaid`, and any `tab` shortcode that declares `codelang`, because the markup explicitly identifies their contents as code. Shortcodes such as `note` and `caution` enclose prose, so stripping them would delete body text. An opening tag with no matching closing tag is left untouched, because treating it as unclosed would drop every subsequent line in a document with unbalanced tags.

Omitting the fourth step prevents accurate sentence splitting. Documents in the AWS doc_source corpus use backslash-escaped punctuation, and leaving those escapes intact inflates mean sentence length by a factor of three or more. `tests/golden/input/en_escaped.md` verifies this behavior: the sentence count is 6 before unescaping and 11 afterward.

Every step preserves the total line count. Removing lines outright would shift line numbers below the edit and produce findings that point to the wrong lines, making them impossible to act on.

### Block classification

| Block category | Detection rule |
|---|---|
| Heading | Up to three leading spaces, followed by one to six `#` characters and a space |
| List item | Optional leading spaces, followed by `-`, `*`, `+`, or a number with `.` or `)`, and a space |
| Table | Line starts with `\|` |
| Quote | Line starts with `>` |
| Prose | Any remaining non-empty line |

The three-space limit on headings follows CommonMark. Four or more leading spaces indicate an indented code block, so a `#` inside one is not classified as a heading.

### Scope of each metric category

| Metric category | Input scope |
|---|---|
| Vocabulary (MATTR, kanji ratio, kango ratio, demonstratives, formal nouns) | Prose and list item bodies |
| Sentence structure (length, commas, endings, renyo, te-form) | Prose only |
| Formatting (prose ratio, list ratio, bold) | Every line |

Headings fall outside the vocabulary and sentence-structure metrics. The register rules (`register/`) and the glossary spelling rule (`glossary/variant`) leave headings alone as well. The rules that read heading text are listed under "Heading rules". The structural rules read headings as document skeleton rather than as strings, so they are not in that list.

The list-ratio denominator counts non-empty lines, and heading lines are among them. A document with many headings therefore shows a lower list ratio.

Vocabulary metrics must never run on prose alone. Some models place almost all content into bullet lists, so analyzing prose alone discards more than eighty percent of the text. For instance, one model in the evaluation corpus wrote only fifteen percent of its output as prose.

## Sentence splitting

Japanese text splits immediately after `。`, `！`, and `？`. Segments shorter than five characters are discarded, along with segments containing no Japanese characters.

English text uses the spaCy sentence splitter. Sentences with fewer than four tokens after punctuation removal are discarded.

## Japanese metrics

Japanese metrics use UniDic for tokenization. IPADIC provides neither word origin nor inflected form, so it cannot be used here. Nothing in its features reveals that `検査` is Sino-Japanese, or that `読み` is a conjunctive form; the kango ratio and the conjunctive-form metric both rest on those two features.

### ja.mattr100

Use a moving window of one hundred tokens across the text, divide the count of distinct tokens in each window by the window width, and average across all windows. In other words, the question is not how many distinct words the document holds, but whether the vocabulary turns over inside any hundred tokens you care to cut. When total tokens fall below the window width, divide the distinct token count of the entire text by the total token count. Surface forms serve as tokens.

The window exists to remove the effect of length. Counting distinct words across a whole document drives the figure down as the document grows, so the same writer scores differently on a ten-thousand-character text and a two-thousand-character one.

Human writing ranges from 0.559 to 0.581, and AI output ranges from 0.629 to 0.665. The threshold is 0.62. Measured for each document, the earlier threshold of 0.60 fires more often than 0.62 on the teaching documents and the product documents written before 2022-11-30. The table below lists the fire rates at the two thresholds.

| Documents | Count | Fire rate at 0.60 | Fire rate at 0.62 |
|---|---|---|---|
| Teaching documents (before 2022-11-30) | 166 | 36.7% | 18.1% |
| Product documents (before 2022-11-30) | 151 | 33.1% | 15.9% |

For the 150 AI documents, the fire rate at 0.62 is 50.0%. D-74 records this measurement.

### ja.renyo_per_1k

Count every verb whose inflected form begins with 連用形 and is immediately followed by a comma; in `設定を読み、検査する`, that is `読み、`. Divide by the character count of prose (excluding spaces) and multiply by one thousand.

### ja.te_per_1k

Count every conjunctive particle whose surface form is `て` or `で` and is immediately followed by a comma. Normalize per thousand characters using the same denominator.

### ja.renyo_te_ratio

Divide `renyo_per_1k` by `te_per_1k`. If the denominator falls below 0.05, omit the ratio rather than reporting it.

Native Japanese human text measures 2.00, translated Japanese measures 1.79, and AI output ranges from 3.62 to 15.94. The threshold is 3.0.

The guidance printed when the threshold is exceeded does not ask for a split alone. Splitting a sentence at a renyo join and stopping there removes the order and causation the original sentence carried and leaves a run of short sentences, so the guidance goes as far as restoring the relation with a subordinate clause or a relation word. D-66 records why.

Among all metrics, this ratio produces the clearest separation between human and AI writing. The te-form reflects spoken usage and connects clauses into a single unit, whereas the renyo form reflects written usage and coordinates clauses in parallel. AI favors the renyo form, corresponding to its overuse of participial clauses in English.

### ja.keishiki_meishi_per_1k

Count every noun token whose surface form is `こと`, `もの`, `ため`, `よう`, `点`, or `場合`, and normalize per thousand characters.

Over whole corpora, human writing measures 11.1, while AI output ranges from 4.99 to 6.95. The threshold is 5.0, and values below it are reported.

The threshold comes from the distribution of the value of each document. The median of 668 documents written by people ranges from 7.21 to 11.99 by source, and the median of 103 AI documents is 3.67. At 5.0 the metric fires on 14.5% of the human documents and on 71.8% of the AI documents. A document with a body shorter than 1,000 characters is not judged. **Because this finding indicates an absence**, it carries no location.

This metric varies with the requested document type. In procedural documents, the AI value over the whole corpus reaches 8.11, above the threshold of 5.0. Severity stays at info until human baselines exist for each document type.

### ja.demonstrative_per_1k

Count every token whose surface form is `これ`, `それ`, `この`, `その`, `これら`, `それら`, `こちら`, `そちら`, `ここ`, or `そこ`, and normalize per thousand characters.

Over whole corpora, human writing ranges from 5.69 to 6.47, while AI output ranges from 1.38 to 3.39. The threshold is 1.5, and values below it are reported.

The threshold comes from the distribution of the value of each document. The table below lists the median of the value of each document and the fire rate at 1.5.

| Documents | Median | Fire rate at 1.5 |
|---|---|---|
| Teaching documents (before 2022-11-30) | 3.34 | 19.7% |
| Product documents (before 2022-11-30) | 3.79 | 20.9% |
| AI documents (103) | 1.92 | 36.9% |

The value of 2.5 chosen in D-71 came from a corpus skewed toward 13 repositories, and it fired on 35.2% and 33.0% of these documents. D-74 records this measurement. This finding likewise indicates an absence and relates to zero anaphora in Japanese.

A document with a body shorter than 1,000 characters is not judged. In a short document, one demonstrative more or less changes the value a great deal, and the metric fires on more than half of the documents written by people. The measured values are in D-70 of the [decision log](decisions.md).

What the shortage means is a repeated noun. Writing `閾値の較正は外れ値境界を使う。閾値の較正はサンプルが少ないと破綻する。` leaves the second sentence without a pointer to the first, whereas `この較正は` lets the reader carry the previous sentence forward.

### ja.topic_shift_ratio

Among the sentences that follow the first in a paragraph, count those that state a topic whose words do not appear in the preceding sentence, and divide by the number of such sentences. The topic is the noun phrase before the first 係助詞 `は` or `も` in the sentence.

A clause marking a condition or a time does not count as a topic. In `判断した場合は戻る`, the word `場合` closes a subordinate clause rather than naming what the sentence is about. Where the topic is a word that points back, such as `これ`, `その` or `前者`, the sentence counts as connected. Sentences that state no topic are not counted either, because Japanese drops a topic that continues.

Human writing centres on 20.8 to 25.7, and AI output on 31.1. The threshold is 0.40. The metric is not computed where a document holds fewer than twenty such sentences, since a handful of cases swings the ratio.

Centering Theory holds that adjacent sentences in coherent text keep their focus on the same entity. This metric counts how often the focus moves without a link to the preceding sentence. In `閾値の較正は外れ値境界を使う。標本の数は少ない。` the second topic is absent from the first sentence; writing `この較正は標本が少ないと破綻する` restores the link.

### ja.kango_ratio

Among content words (nouns, verbs, adjectives, adverbs, and adjectival nouns), compute the proportion whose word origin is `漢`. The denominator is the count of content words with origin `和`, `漢`, `外`, or `混`.

Human writing ranges from 0.326 to 0.397, while AI output ranges from 0.455 to 0.519. The threshold is 0.42. Because document type and subject matter affect this ratio, severity stays at info.

This value must not be lowered by swapping in native Japanese verbs; D-27 records that failure. Where the kango ratio does need to come down, use an established loanword: writing `ログ` for `記録` lowers the ratio and leaves the register intact.

### ja.wago_verb_ratio

Divide the count of native Japanese (wago) verbs of the verb table by the combined count of native verbs and Sino-Japanese (kango) verbs of the same table. The metric is measured on `Document::body()`. The verb table is the table titled 和語の動詞と漢語の動詞 in the `ja-style` skill, and it pairs verbs such as `選ぶ` with `選択する`, `使う` with `使用する`, and `確かめる` with `確認する`.

A native verb is counted when a token is a verb and its dictionary lemma is in the verb table. A Sino-Japanese verb is counted when a noun of the verb table, such as `選択` or `変更`, is directly followed by a verb of the する family. A verb of the する family is a token whose part of speech is 動詞 and whose subcategory is 非自立可能, which covers `する`, `した`, `される`, and `できる`. The verb `異なる` is counted as the Sino-Japanese side of `違う`.

The pair of `要る` is not counted, because `必要` is not a verb. `出す` and `合わせる` are not counted either; D-92 rejected them.

The metric is not measured when a document has fewer than 20 verbs of the verb table in total. The threshold is 0.5, and values above it are reported. The severity is info. The metric is not applied to the `column` document type.

The table below lists the values measured for each document. The fire rate is the share of the judged documents whose value is above 0.5.

| Corpus | Median | Fire rate at 0.5 |
|---|---|---|
| `pro_ja` (product documentation) | 0.14 | 3.5% |
| `howto_ja` | 0.12 | 16.0% |
| `readmes_ja` | 0.35 | 32.1% |
| `zenn_ja` | 0.43 | 40.2% |
| `native_ja` | 0.48 | 44.2% |
| `qiita_ja` | 0.58 | 60.1% |
| `ai_columns_ja` | 0.69 | 75.6% |
| `ai_docs_ja` | 0.83 | 85.7% |

The metric separates product documentation from AI documents. However, articles and READMEs written by people also exceed 0.5 in 32% to 60% of cases. The metric therefore marks a register closer to speech, not AI authorship, which is why the severity is info. D-94 records this measurement.

### ja.kanji_ratio

Divide the count of kanji characters (U+4E00 through U+9FFF) by the total count of Japanese characters (hiragana, katakana, and kanji).

### ja.prose_ratio and ja.list_ratio

The prose ratio divides the character count of prose by the combined character count of prose and list item bodies. The list ratio divides the count of list item lines by the total count of non-empty lines.

Both counts exclude spaces.

The prose ratio is reported below 0.50, and the list ratio above 0.50. D-74 changed the thresholds from 0.75 and 0.25 to 0.65 and 0.35, based on a measurement of the teaching documents and the product documents written before 2022-11-30. On 2026-12-06, the threshold of the list ratio was relaxed to 0.50 for every document type, because a list often makes a technical document easier to read. The threshold of the prose ratio was changed to 0.50 at the same time, because the share of prose falls when list lines increase. With this change, the share of documents in which the list ratio or the prose ratio is reported fell. The table below lists the shares before and after the change.

| Metric | Corpus | Documents | Before | After |
|---|---|---|---|---|
| List ratio | `pro_ja` | 798 | 33.5% | 8.5% |
| List ratio | `ai_docs_ja` | 150 | 65.3% | 29.3% |
| Prose ratio | `pro_ja` | 798 | 25.4% | 7.3% |
| Prose ratio | `ai_docs_ja` | 150 | 84.7% | 62.7% |

D-109 records this change.

## English metrics

Only three English metrics passed validation. Participial clauses and nominalization overlapped with the human range, and the 5.3 effect size reported in prior work did not replicate on the document-writing task.

### en.mattr100

The formula matches the Japanese definition. Tokens are lowercased surface forms with symbols and spaces excluded.

Human writing ranges from 0.58 to 0.69, and AI output ranges from 0.72 to 0.82. The threshold is 0.71. Every AI condition exceeds every human corpus, making this the most consistent metric in the set.

### en.prose_ratio

The formula matches the Japanese definition. Human writing ranges from 0.66 to 0.97, and AI output ranges from 0.31 to 0.56. The threshold is 0.65.

### en.simile_marker_per_1k

Count case-insensitive occurrences of the phrases below and normalize per thousand words.

`like a` / `like the` / `as if` / `as though` / `akin to` / `similar to` / `think of it as` / `imagine` / `analogous to` / `for example` / `for instance`

Human writing ranges from 0.84 to 2.54, while AI output ranges from 0.00 to 0.60. Values below the 0.8 threshold are reported.

**A document of fewer than 1,250 words is not compared against the threshold.** A single marker reaches the threshold of 0.8 at 1000 ÷ 0.8 = 1,250 words. Below that length the outcome is binary, under the threshold with no marker or over it with one, and the metric has too little resolution.

Before the lower bound was introduced, the metric fired on 45% of the reference corpus and 75% of ADRs. With it, the rates fell to 1% and 4%. D-43 records the details.

The lower bound applies when the value is compared with the threshold, not when it is computed, because the density itself can be computed at any length.

AI frequently uses figurative terms without marking the comparison. This metric aligns with the convention of avoiding bare metaphors in favor of explicit similes or concrete examples: stating that a cache behaves like a queue marks the comparison, whereas calling the cache a queue does not.

## M rules

### M1: List lead-ins

The lead-in is the closest non-empty line preceding a list. When that line is a heading or another list item, no evaluation is made.

Japanese lead-ins are classified using the criteria below.

| Result | Condition |
|---|---|
| ok | Line ends with `。`, `！`, or `？` |
| ok | Line ends with `:` or `：` preceded by a noun, suffix, or pronoun |
| ng | Line ends with `:` or `：` preceded by a predicate |
| ng | Final token is a particle |
| ng | Final token is a verb or auxiliary in 連用形 |
| other | None of the conditions above apply |

In English, a line ending in `:` is classified as ok when it contains `the following`, `as follows`, `these`, `below`, `steps`, or `following`, and as ng otherwise. A line ending in `.`, `!`, or `?` is classified as ok.

A stricter check would verify the presence of a finite verb. Even without that check, this rule distinguishes the AWS S3 user guide (30 incomplete versus 145 complete) from the Linux kernel documentation (105 incomplete versus 16 complete).

The violation rate is `ng / (ok + ng)`.

The severity of `maint/list-lead-in` is info; it was changed from error. The rule fires on documents written by people as often as on AI documents. The table below lists the fire rate per document.

| Language | Human documents | AI documents |
|---|---|---|
| Japanese | 21.8% | 9.3% |
| English | 44.8% | 42.0% |

The detection conditions are unchanged. D-93 and D-94 record the reasoning.

### M2: Item counts in prose

In prose outside headings, match the patterns below.

In Japanese, match a numeral followed by `つ`, `個`, `点`, `種`, or `類`, and then one of `理由`, `方法`, `ポイント`, `点`, `要素`, `ステップ`, `手順`, `方針`, `特徴`, `観点`, `側面`, `利点`, `欠点`, `課題`, `原則`, `要因`, or `種類`. Forms such as `以下の3つ`, `次の2点`, `3つある`, and `3つあります` also match.

In English, match `two` through `seven`, or `2` through `7`, followed by one of `reasons`, `ways`, `steps`, `things`, `types`, `categories`, `benefits`, `points`, `factors`, `approaches`, `options`, `principles`, `rules`, `components`, or `parts`. A noun that follows `key` or `main`, as in `three main approaches`, also matches.

Stating an item count in prose becomes inaccurate the moment an item is added or removed.

**Findings are reported only when the count refers to upcoming items.** The table below lists the qualifying signals.

| Signal | Rationale |
|---|---|
| Sentence contains 以下, 次の, 下記, `following`, `below`, or `these` | Explicitly announces upcoming items |
| Followed by a list, heading, or table | Separate structure editable independently of the sentence |
| Followed by prose containing an enumerating word | Likewise editable independently of the sentence |

Counts resolved within the same sentence are ignored, as in `無効化の方法は大きく分けて二つある。時間で切る方法と、変更を検知して切る方法である。` Adding a third method requires editing that passage anyway, so the count cannot become inconsistent with the items.

This condition was derived by classifying 168 matches across 798 reference documents. Out of 81 matches with no forward-reference marker followed by prose, only 3 contained an enumerating word. Applying the filter reduced matching documents from 112 to 67, as recorded in D-45.

The English enumerating words (`first`, `second`, and `one is`) were adapted from the Japanese rule rather than measured on an English corpus.

### M3: Numbered headings

Count every heading line where `#` is followed by a number and then `.`, `、`, `)`, `章`, or `節`. The scope is every heading except the title; the body is never read. The judgment lives in `headings.rs`.

Document titles are excluded. Architecture decision records use titles such as `# 3. Title`, where the number identifies the record rather than a section sequence that changes when sections move. Because 155 of 190 published ADRs triggered false positives, the leading level-one heading is exempt.

The rule is not reported for a document whose document type is `design`. Numbering the section headings is recommended in design documents and specifications, and suikou treats a specification as a document of the `design` type. The table below lists the documents in which two or more headings other than the title contain a section number.

| Corpus | Documents | Documents with section numbers |
|---|---|---|
| Japanese specifications that organizations publish as PDF | 27 | 23 (85.2%) |
| Rust RFCs | 200 | 0 |

The count for the specifications includes conversion errors, because the conversion from PDF to Markdown treats a short line that begins with a number as a heading when the PDF has no bookmarks. The measurement supports the recommendation for Japanese specifications, whereas applying the recommendation to the entire `design` type is a decision of the user and not a result of the measurement. The rules that "maint/section-number-order and maint/section-reference: Section numbers and references" describes check that the numbers follow one another, and that a reference such as "see Section 3.2" points to an existing section.

### maint/section-number-order and maint/section-reference: Section numbers and references

`maint/section-number-order` and `maint/section-reference` check the section numbers in the headings and the references that the body makes to those numbers. Both rules have the severity warning. They were added because numbering the section headings was allowed for the `design` type (D-103). The reason for forbidding numbers is the work of correcting the numbers and the references when a section is added or removed, and these rules detect a correction that was missed.

The rules are reported only for a document in which headings may contain section numbers, that is, a document for which `maint/numbered-heading` is not reported. With the built-in profiles, this is a document of the `design` type. For other documents, `maint/numbered-heading` reports the numbers themselves, and `maint/section-number-order` and `maint/section-reference` report nothing. In addition, the rules are checked only when the document has two or more numbered headings other than the title.

The table below lists the forms that count as a section number in a heading.

| Form | Condition | Example |
|---|---|---|
| A single number | The number is followed by `.`, `、`, `)`, `章`, or `節`. These are the same forms as in `maint/numbered-heading`, and `第` may precede the number | `## 1. 概要`, `## 第2章 設計` |
| A dotted number | The parent number appeared in an earlier heading. The parent number is `1` for `1.1` and `2.3` for `2.3.1` | `1.1`, `2.3.1` |

A heading such as `## 0.7.0` in a change log is therefore not a section number.

`maint/section-number-order` reports a heading whose number does not follow the numbers before it. A number follows when it is the first child of the previous number, or when it is the next sibling of the previous number or of one of its ancestors. The first case is `1` followed by `1.1`, and the child starts at `0` or `1`. The second case is `1.2` followed by `1.3`, or `1.2` followed by `2`.

Single numbers may restart at `1` under each parent heading when the subsections are at a deeper heading level. In contrast, a skipped number, as in `1.` followed by `3.`, and a repeated number, as in `1.` followed by `1.`, are reported. The report displays the previous number.

`maint/section-reference` reports a reference in the body to a section number that no heading of the document has. The rule recognizes the Japanese forms `3.2 節`, `3.2節`, `第3章`, and `3章`, and the English forms `Section 3.2`, `Chapter 3`, and `§3.2`.

`maint/section-reference` skips a block that names another document. A block names another document when it contains `RFC`, `KEP`, `ADR`, `ISO`, `IEC`, `IEEE`, or `JIS` followed by a number, a file name that ends in `.md`, `.pdf`, or `.html`, or `第N部` or `第N編`. In contrast, a reference to a section of another document that is written without such a marker is reported. This is a known false positive.

The table below lists the number of documents in which each rule is reported.

| Corpus | Documents | `maint/section-number-order` | `maint/section-reference` |
|---|---|---|---|
| Design documents (`typed_ja/design`) | 25 | 0 | 0 |
| Design documents (`pre_llm/design`) | 27 | 0 | 0 |
| Kubernetes enhancement proposals | 265 | 0 | 0 |
| `pro_ja` | 798 | 0 | 0 |
| Japanese specifications converted from PDF (`pre_llm/spec_pdf_ja`) | 28 | 7 | 6 |

The examples examined in the Japanese specifications converted from PDF are conversion artifacts, in which a table of contents is repeated as headings, and references to another part of a multi-part standard.

The textlint preset does not implement `maint/section-number-order` or `maint/section-reference`.

### M4: Manual list numbering

Count every list item using `-`, `*`, or `+` whose body starts with a number followed by `.` or `)`.

### M5: Parallel list endings

Group all items within a single list by the form of their ending.

Japanese separates items into three groups: those ending with a full stop, those ending with a noun, and those ending with a predicate. English separates items into two groups: those ending with a period and those that do not.

A list containing items from two or more groups is classified as mixed. The mixed rate divides the count of mixed lists by the total count of lists containing two or more items.

The severity of `maint/parallel-items` is info; it was changed from error. The rule fires on documents written by people as often as on AI documents. The table below lists the fire rate per document.

| Language | Human documents | AI documents |
|---|---|---|
| Japanese | 44.4% | 62.0% |
| English | 51.8% | 43.5% |

The detection conditions are unchanged. D-93 and D-94 record the reasoning.

### M6: Time-dependent expressions

Count every occurrence of the expressions below. Two occurrences on the same line count as two findings. The scope is headings including the title, plus prose, list items, tables, and quotes. The body loop excludes `BlockKind::Heading` and nothing else, so text inside a block quote is checked too. The heading judgment lives in `headings.rs`, and its positions join the body positions in a single finding.

In Japanese, match `現在のところ`, `現在は`, `現在では`, `現在でも`, `現在も`, `現在、`, `現時点`, `今後`, `将来的に`, and `現行の`, plus `最近`, `近年`, `直近`, `先日`, `従来`, and `当面`.

In English, match `currently`, `presently`, `eventually`, `soon`, `as of this writing`, `at present`, `in the future`, `in the near future`, and `for now`, plus `recently`, `lately`, `these days`, `nowadays`, `so far`, `for the time being`, and `up to now`.

Both groups exhibit the same issue: each expression takes the time of writing as its reference point. Google's guidelines on timeless documentation single out `recently`, `soon`, and `new`, and the remaining items complete that set.

The rule reports `現在` only in the forms that point at the time of writing, and `現在` alone is not in the list. `現在の値` and `現在選択されている` point at the time of an operation and are not reported, whereas `現在は未対応である` and `現在、この API は2つの型を持つ` point at the time of writing and are reported. The table below lists what follows the 664 occurrences of `現在` in `pro_ja`.

| What follows `現在` | Share |
|---|---|
| `の` and a noun | 56% |
| A verb or a noun directly | 30% |
| `、` | 7% |
| `は` | 3% |
| `のところ` | 2% |

`まもなく`, `目下`, and `順次` were removed from the Japanese list. Of these, `順次` names the order of processing, as in `順次実行する`. The English list is unchanged.

The severity of `maint/time-dependent` is info; it was changed from error. As a result, a finding of this rule does not affect whether a check passes. In addition, the built-in profiles `oss` and `service` do not apply the rule to the `readme` and `column` types. D-98 records the reasoning.

The rule reports nothing for a document that states a date in its front matter, or a date in parentheses at its beginning or at its end. The beginning is the blocks from the title to the heading that follows it, and the end is the last block of the document. For example, the beginning contains `(Last updated: December 6, 2026)`, or the end contains `(As of December 6, 2026)`. Both full-width `（）` and half-width `()` parentheses qualify, and a front matter field such as `date:` needs no parentheses. A date outside parentheses in those blocks does not date the document; for example, a line `Last updated: December 6, 2026` does not qualify. The parentheses are required because a date in a sentence of the body is otherwise treated as the date of the document.

A date contains a year and a month, as in `2026-12-06`, `2026/12`, `2026年12月6日`, `2026年12月`, `December 6, 2026`, `6 Dec 2026`, and `December 2026`; a year alone does not qualify, and neither does a date in a section in the middle of the document. A date in parentheses directly after the word, as in `currently (as of December 2026)`, is covered by the per-sentence check that "Skipping sentences with an absolute anchor" describes.

The table below lists the share of documents in which the rule is reported, in the measurement of 2026-12-06.

| Corpus | Documents | After the date of a document is taken into account | Before the date of a document is taken into account |
|---|---|---|---|
| `adrs_ja` | 123 | 39.0% | 45.5% |
| `ai_docs_ja` | 150 | 31.3% | 34.0% |

The values before the date of a document was taken into account were measured without `直近` in the Japanese list.

### Unanchored relative time spans

Durations measured relative to the time of writing cannot be listed as fixed words because they contain numbers, as in `直近3ヶ月`, `過去2年`, `in the past three months`, `last week`, and `next month`. Pattern matching detects them instead.

### Skipping sentences with an absolute anchor

Referring to a point in time is not an error; the error is phrasing whose meaning changes depending on when it is read. When the same sentence includes an absolute anchor, the rule skips that sentence.

| Anchor type | Example |
|---|---|
| Calendar year | `Measured in March 2026` |
| Version number | `verified against lindera 6.0.0` |
| Numbered document | `RFC 7322 states` |

`Verified against lindera 6.0.0` states a past fact that remains accurate over time, whereas `Currently, the feature order is this` changes truth value depending on when it is read. What distinguishes them is the anchor, not the grammatical tense.

Anchors apply only within the same sentence; a year in an adjacent sentence of the same paragraph does not exempt the sentence being checked. Only a `v`-prefixed version or a three-part version number qualifies as a version anchor, preventing expressions such as `2.5 times` from matching.

This mechanism operationalizes the policy permitting deliberate references to a point in time. Rather than leaving the decision to subjective judgment, the rule reduces it to checking for the presence of an anchor.

### Narrow scope of the English term list

The English term list is limited to the strict set above. Adding `new`, `now`, `future`, and `existing` increases false positives sharply: with those words included, Google eng-practices recorded the highest violation rate of any corpus at 6.13, whereas with the strict set it recorded the lowest rate of any corpus at 0.58.

This is the single rule that a brief instruction fails to enforce. Applying it in the pre-generation layer requires listing each prohibited term explicitly.

### M7: Trailing enumeration markers

In Japanese, match lines ending with `など` or `等`. In English, match lines ending with `etc.`, `and so on`, or `and more`.

Both prose and list items are evaluated.

### maint/inconsistent-notation: Mixed notations

This rule emits a warning when one document writes a noun in two notations. The rule runs on Japanese documents only.

The reported positions are those of the rarer notation. The text of each position displays the two notations in the form `rarer→more frequent`, as in `サーバ→サーバー`. When the counts tie, the longer notation is treated as the one to retain.

The table below lists the nouns in scope.

| Scope | Condition | Example |
|---|---|---|
| Katakana nouns that differ only by a final long vowel mark | The stem has at least two characters | `サーバ` and `サーバー` |
| Nouns made of kanji and hiragana | Both notations have the same kanji in the same order, at least two kanji, and the same word origin (語種), and one notation is the other with characters removed | `割当` and `割り当て`, `呼出し` and `呼び出し` |

The pairs below are not reported.

| Pair not reported | Example |
|---|---|
| Kanji against hiragana | `時` and `とき` |
| A long vowel mark inside a word | `パス` and `パース` |
| A Sino-Japanese word against a native word | `置換` and `置き換え` |
| Katakana against the original English | `ホットストア` and `hot store` |

Kanji against hiragana is not reported because both notations occur in 142 documents of `pro_ja`, and a convention separates them by use.

The rule is measured on the blocks that `Document::body()` returns, the same blocks that the register rules read. Code is excluded.

The table below lists the fire rate per document.

| Corpus | Documents | Fire rate |
|---|---|---|
| `pro_ja` | 798 | 4.6% |
| `ai_docs_ja` | 150 | 8.0% |
| `zenn_ja` | 702 | 9.4% |
| `native_ja` | 223 | 16.6% |

The rule rests on the [JTF 日本語標準スタイルガイド（翻訳用）](https://www.jtf.jp/tips/styleguide), version 4.0 (2026). D-95 records the reasoning. The rule is not ported to the textlint preset.

## Heading rules

The rules that read heading text live in `crates/suikou-core/src/headings.rs`. When each rule narrows its own block scope, nothing short of reading the implementation tells you which rules reach headings.

`structure/missing-section`, `structure/section-order`, and `structure/empty-section` are not in this list. They read headings to decide which sections exist and in what order, not to inspect the text.

| Rule | Headings it reads |
|---|---|
| `structure/heading-form` | Chapter titles only |
| `maint/numbered-heading` | Every heading except the title |
| `maint/section-number-order` | Every heading except the title |
| `maint/section-reference` | No heading; the rule reads every block except headings |
| `structure/numbers-in-sentence` | No heading; the rule reads prose blocks and list items |
| `maint/time-dependent` | Every heading, title included |
| `glossary/defined-name` | Every heading, judged together with the body |

One rule id yields one finding. For a rule that reads both the body and the headings, the heading side returns positions only and the body side folds them into a single finding. Two findings would print the same rule explanation twice in the Markdown output and would apply `MAX_POSITIONS_PER_RULE` once per producer.

### structure/heading-form: Chapter titles ending in a predicate

This rule emits a warning when the last morpheme of a chapter title is a verb, an auxiliary verb, or an adjective.

A chapter title is whatever `structure::sections` returns: the leading level-one heading is the document title rather than a section, and only the shallowest remaining level counts as a chapter. The level is not pinned to two, so a document that starts at `##` and one that starts at `###` share a single definition.

The tail is trimmed before the judgment. Punctuation goes, and a closing bracket takes everything back to its opening bracket with it, so that `設定を変更する（任意）` still reads as a predicate ending. A closing bracket with no opener trims nothing. A heading with no Japanese character is skipped, because applying a Japanese tokenizer to an identifier heading says nothing about its form. For instance, `ja.renyo_per_1k` ends in a symbol token that carries no grammatical form at all.

The rule runs on Japanese documents only. English draws no line between a noun phrase and a predicate ending, and the English path never loads a tokenizer.

The table below lists how often chapter titles and the headings below the chapter level end in a predicate in the reference corpora.

| Corpus | Documents | Chapter titles | Headings below the chapter level |
|---|---|---|---|
| Native Japanese authors | 798 | 3.34% | 13.04% |
| Published ADRs | 123 | 1.78% | 6.29% |
| Procedure documents | 200 | 11.16% | 13.12% |
| AI outputs | 150 | 6.37% | 22.80% |

For chapter titles, human and AI distributions do not separate, so the figure cannot serve as a style signal; the rule rests instead on deviation from the convention that dominates the reference corpus.

Below the chapter level the rate rises. For native authors that is 3.9 times the 3.34% of chapter titles, so a predicate ending is a legitimate form at the lower levels. Only chapter titles are therefore in scope. Every figure comes from `examples/structure_rate.rs`.

The rule is off for the `howto` and `log` doctypes. A chapter of a procedure document is a single operation and a chapter of a work log is a task, so a predicate ending is correct in both. For example, `テーブルを作成する` names the step the reader performs. Even on how-to guides confirmed to be written by people, the rule fires far above the 10% that counts as a fit. The table below lists the fire rates.

| How-to guides | Count | Fire rate |
|---|---|---|
| Fetched at a commit before 2022-11-30 | 39 | 20.5% |
| Kubernetes task pages translated by people | 111 | 44.1% |

The `log` basis is this repository's `docs/content/ja/decisions.md`, where 49 of 50 chapter titles (98.00%) end in a predicate. Its sibling `TASKS.md` reaches only 2 (6.06%), because those chapter titles close with `（済み）` and trim down to a noun phrase. One doctype, two conventions. The `decision` doctype keeps the rule: a published ADR carries its decision statement in the level-one title, which `structure::sections` drops, leaving noun-phrase section names to be judged. That corpus fires at 4.9%, inside the target.

Documents that declare no doctype are in scope. Per-doctype exclusions engage only once a doctype resolves, so an undeclared procedure document draws findings at the 24.5% rate. Such a document either declares its doctype or turns the rule off in `.suikou/profile.toml`.

See D-52 in [Decision record](decisions.md) for the reasoning.

## Register rules

### register/rare-wago: Overused native Japanese words

This rule flags native Japanese content words that occur much more frequently in the target text than in professional Japanese technical translation. It inspects only content words of native origin and skips numerals and single katakana characters. Because domain terminology relies primarily on Sino-Japanese words and loanwords, restricting the check to native words keeps technical terms out of the results.

The rule reports only verbs, adjectives, adjectival nouns (形状詞), and adverbs; nouns are not reported. The problem the rule addresses is an action or a state written with a native word where technical documents use a Sino-Japanese word. Most of the nouns reported before this restriction were subject-matter nouns such as `角`, `波`, `枠`, and `切り替え`. The table below lists the fire rate before and after the restriction.

| Documents | Count | Before | After |
|---|---|---|---|
| Human documents | 798 | 21.6% | 11.8% |
| AI documents | 150 | 68.0% | 50.7% |

D-93 records this measurement.

A word must occur three or more times to trigger a finding, because a single occurrence cannot be distinguished from an isolated phrasing choice.

Two statistical criteria determine whether a finding is reported, and a word must meet both.

- Dunning's (1993) log-likelihood ratio must reach 15.13 (p < 0.0001 at one degree of freedom).
- Hardie's (2014) Log Ratio must reach 7.0 (128 times the reference rate).

Statistical significance alone is insufficient, because using a common word slightly more often can still reach significance at this corpus size.

The reference frequency table is stored in `crates/suikou-core/data/register_ja.toml`. It is built from 652 Japanese documentation pages from Kubernetes, MDN, and Vue, totaling roughly 290,000 content words. Tutorials are excluded due to their different register, and a word must occur in at least two domains to be included. Running `research/lexshift/build_reference.py` rebuilds the table.

Words listed in `.suikou/terms.toml` and `.suikou/register-allow.toml` are skipped, because the web-documentation reference corpus contains few terms from measurement and arithmetic.

### register/prefer-katakana: Sino-Japanese words replaced by loanwords

Some concepts can be written either as a Sino-Japanese word or as a katakana loanword. When professional Japanese translation prefers the loanword, the lookup table stores the pair and the rule reports the Sino-Japanese form. Because detection uses a lookup table rather than a statistical threshold, every occurrence is reported.

The table is stored in `crates/suikou-core/data/kata_pairs_ja.toml`. Candidate pairs were compiled manually and filtered using cross-domain counts: a pair is adopted only when it meets all of the following conditions.

- The loanword outnumbers the Sino-Japanese word by at least two to one.
- The pair reaches twenty occurrences.
- The Sino-Japanese form occurs at most sixty times.

The upper limit filters out words with multiple senses. Professional translators use 対象, 対応, and 状態 frequently, but not always in the sense expressed by the loanword. Limiting the table to Sino-Japanese words that professionals rarely use ensures that each pair remains reliable as a substitution.

A match preceded by a noun is skipped as part of a compound, avoiding incorrect rewrites of 版 in terms such as 英語版 or 第3版.

A match followed by する or できる is skipped too. In that position the word is used as a verb, for example 記録する for recording a state, and the katakana noun cannot replace it. In 798 human translations, 55 of the 65 findings of 記録→ログ were this use. D-80 records this measurement.

Projects using a listed word in a different sense can exempt it in `.suikou/register-allow.toml`.
## Structural rules

Unlike the style rules, the structural rules do not depend on the language. Which sections a document has, the order of the sections, and the size of a paragraph are properties of the logic of the document, not of its vocabulary. The measurement agrees: paragraphs of seven or more sentences are 0.27% of the paragraphs in professional English documents and 0.59% in professional Japanese documents, the same order of magnitude in both languages. Only the names of the sections and the way a sentence is split are defined for each language.

The structural rules rest on several sources. The frame of required sections and a recommended order comes from RFC 7322, which also states that a section may consist only of subsections. The sections of each document type follow the Rust RFC template, the Kubernetes Enhancement Proposal, the Architecture Decision Record of Michael Nygard, and Diátaxis. The rule that a paragraph holds one idea comes from the Google developer documentation style guide and from Strunk's The Elements of Style. The rule that the title states the subject and that the headings show the outline comes from the Japanese government guideline on writing official documents.

### Doctypes

The document types are defined in `crates/suikou-core/data/structure.toml`. Each document type holds the required sections, the recommended order, the synonyms of each heading, what the reader wants to know in each section, and what to write in the section.

A section can also hold `scale`, a guide to how much to write. `plot` and `brief` print `scale`; `check` does not check it, because in human documents the quartiles spread to 2.5 or 3 times the median and no threshold separates them. Following D-46, only the `readme` document type sets `scale`.

| Document type | Use |
|---|---|
| `design` | A proposal and its design: what is built, why it is needed, and how far it goes |
| `enhancement` | A proposal that is introduced in stages, with a test plan, promotion criteria, and a rollback |
| `decision` | The record of a decision: the context, the decision, and the consequences |
| `howto` | A procedure that starts at the prerequisites and ends at the check of the result |
| `reference` | Definitions and specifications. No section is required |
| `log` | A document that collects records: decision records, a task list, a change history |
| `readme` | A README, whose lead paragraph states what the subject is |
| `overview` | An entry-point document that starts from what the subject is |
| `column` | A column: a casual article for a technical blog or a posting site. No section is required |
| `notice` | A notice of third-party material, separating the terms of the project, the work of others, and what is not distributed |
| `skill` | Instructions that an agent follows, stating when to use the skill and what to do. No section is required; `brief` prints the norms |

To choose a document type, run `suikou doctype`, which prints the questions. At most two questions decide the document type. The command prints the questions as they are and does not read input, because CI and agents call the command. The questions are defined under `[[select]]` in `structure.toml`, and a test confirms that every document type can be reached.

The declaration of the document type is read from the place nearest to the document first.

| Place | Example |
|---|---|
| Front matter | `doctype: "design"` |
| A field that another tool wrote, through a mapping | `[front_matter]` and `[front_matter.map]` |
| `[paths]` in `.suikou/structure.toml` | `"README.md" = "readme"` |
| The top of the plot | `<!-- suikou:doctype design -->` |

When more than one path prefix matches, the longer prefix is used.

Some documents declare the document type in a field with another name, such as `content_type` in Hugo. A mapping from the field and its values to the document types lets `check` read the document type without changing the documents.

```toml
[front_matter]
field = "content_type"

[front_matter.map]
task = "howto"
reference = "reference"
```

A value that is not in the mapping does not decide the document type, so that an unknown value is not assigned by guess.

A plot is generated with `--doctype`, so the plot already holds the document type, and a document written from the plot needs no declaration of its own. The plot holds the document type in an HTML comment so that the mark is not shown to a reader of the rendered Markdown.

A document that declares no document type in any of these places gets no rule that depends on the document type. A document without a declaration therefore does not start to fail when a rule is added later.

When the declared document type is not defined, `check` exits with an error. If `check` ignored the declaration, a misspelled document type would turn the check off without notice.

`skill` is the document type for instructions that an agent reads and follows. The norms of `skill` come from Anthropic's Skill authoring best practices. That guide prescribes no sections, so `skill` requires no section and `brief` prints the norms.

The rules that apply to `skill` differ from the other document types. History and options that were tried give the agent nothing, so `skill` does not carry `work_notes_ok` and `structure/work-note` reports them. A heading in a skill names a step, so `structure/heading-form` does not apply. The metrics that assume prose do not apply either, because a skill consists mostly of numbered steps and lists and no corpus of skills has been measured. D-68 records the reasoning.

### structure/missing-section

This rule reports a required section of the declared document type that has no matching heading. The severity is error.

A section is matched to a heading through the synonyms of the heading. The first level-one heading is the title of the document, not a section, so the rule does not match it. The rule looks for a section at any heading level, because the heading level is a choice of format and not a difference in meaning: in a KEP, for example, `Goals` is a `###` heading under `## Motivation`.

The order of the sections, in contrast, is checked only among the top-level headings, because comparing a nested heading with a top-level heading has no meaning. D-47 records the reasoning.

Only the section that states the subject may be replaced by prose directly under the title. Such a section carries `lead_ok`. The abstract of RFC 7322 sits between the title and the table of contents without a heading, and a README has the same shape. Requiring a heading there makes the document harder to read.

The replacement is allowed by the nature of the section, not by its position. If the position decided it, the lead paragraph would satisfy whichever required section came first, and all 120 Kubernetes concept pages would pass the required section of `howto`. A lead paragraph cannot replace the prerequisites or the context. D-31 records the reasoning.

The headings are matched against both the Japanese synonyms and the English synonyms, because a document written in Japanese sometimes uses English headings.

The message does not only report that the section is missing. The message also states what the reader wants to know in the section and what to write there.

The required sections differ by document type. `howto` requires only the prerequisites; the steps and the verification are not required. Applied to 120 Kubernetes task pages, a rule that required them fired on 120 pages for the steps and on 113 pages for the verification, because the steps are the whole body of such a page and not a section of their own. D-31 records the reasoning.

A section that is not required still holds what the reader wants to know and what to write. `plot` and `brief` still print "How is it done?" and "How do I know it worked?". What can be detected mechanically and what the writer should consider before writing are not the same.

### structure/section-order

This rule reports sections that are not in the order that the document type recommends. The severity is warning, because the order is a way to make the document easier to read and not a strict rule.

The recommended order was checked against 190 published ADRs. Of those, 189 could be checked, and the rule fired on none.

### structure/long-paragraph

This rule reports a paragraph with more sentences than `MAX_SENTENCES_PER_PARAGRAPH`. The severity is warning. The limit is six sentences, because the Google developer documentation style guide gives five to six sentences as the upper guide.

A blank line ends a paragraph. Japanese sentences are split with `split_sentences_ja`. In English, a full stop ends a sentence only when a space follows it, so that a decimal such as `11.095` is not split and the number of sentences is not counted too high.

### structure/empty-section

This rule reports a leaf section that has no body. The severity is warning.

A section that has subsections may have no body of its own, as RFC 7322 states. A section that holds only a code block counts as a section with a body.

### structure/plot-mismatch

When a plot exists under `.suikou/plans/`, this rule compares the headings of the plot with the headings of the document and reports a difference. The severity is warning.

A plot is a working file that is not under version control, so CI does not see it. The rule works only on the local machine and inside the working loop of an agent.

### structure/work-note

This rule detects the working notes of the author in a document that is meant for readers. The severity is warning. The rule looks for four kinds of expression, listed as the patterns in the table below.

Whether the rule runs depends on the document type. The rule does not run for a document type that carries `work_notes_ok`, which are `design`, `decision`, and `log`, because in those document types the options that were considered and rejected are the content to convey.

| Pattern | README | Reference (en) | Reference (ja) | Rust RFC | ADR |
|---|---|---|---|---|---|
| Options tried | 0.4% | 0.2% | 0.1% | 4.5% | 3.2% |
| Things found out | 0% | 0.3% | 0.1% | 7.5% | 1.6% |
| Stage of the work | 0% | 0% | 0.1% | 0% | 0.5% |
| How it used to be | 0% | 0.3% | 0.3% | 5.0% | 0.5% |

The history of a change was not adopted as a pattern. In English, eight of its eleven occurrences pointed the reader somewhere, and in Japanese the expression cannot be told apart from an ordinary verb.

In Japanese, `未実装` and `未対応` are also reported as the state of the work. The table below lists the documents in which they appear.

| Documents | Count | Documents with `未実装` or `未対応` |
|---|---|---|
| AI documents | 150 | 18 (12.0%) |
| Documents written in Japanese by people | 223 | 1 |
| Human translations | 798 | 0 |

The English `not implemented` and `for now` are not included, because they appear at the same rate in documents written by people.

A span inside quotation marks is not searched. In Japanese these are corner brackets and double corner brackets, and in English double quotation marks. Words inside quotation marks explain a form or report what someone else said; they are not a work note of the author. This keeps the rule from firing on a document that explains the rule. On 2,390 documents written by people and by AI, the number of documents that match did not change. D-71 records the reasoning.

To quote one of these expressions as an example, write the expression as code. Written as prose, the expression is detected.

The rule does not run for a document that declares no document type, because the rule cannot tell whether such a document is meant for readers. D-40 and D-42 record the reasoning.

### structure/lead-opener

This rule checks how the lead paragraph opens. The severity is warning. The lead paragraph is the first prose after the title and before the first section heading. The rule reports nothing for a document without a lead paragraph.

The patterns are defined for each language.

| Pattern | Japanese | English |
|---|---|---|
| Opening with a generality | `近年`, `従来`, `昨今` | `In recent years`, `Traditionally` |
| Opening with the history of the author | `筆者は`, `当初は` | `I built`, `We decided`, `Originally` |
| Opening with the purpose of the document | `本文書の目的は` | `The goal of this`, `This aims to` |

The patterns were adopted from measurement. Among 831 lead paragraphs, none of the three patterns occurred. The table below lists the lead paragraphs that were examined.

| Corpus | Lead paragraphs |
|---|---|
| READMEs of well-known open-source projects | 199 |
| Rust RFCs | 20 |
| ADRs | 10 |
| English documents of the reference corpus | 602 |

In Japanese, none occurred among 653 lead paragraphs of the reference corpus.

Self-reference (`本文書は`, `This document describes`) is not a pattern. It occurs in 37 of the 602 English reference documents (6%) and is a natural opening for the description of an API specification.

On 2,080 real documents the rule fired on none. D-39 records the reasoning.

The rule does not detect the notes of the author directly, and notes in the middle of a document are outside the rule. By making the lead paragraph start from the subject, the rule moves such notes toward the end of the document.

### structure/numbers-in-sentence

This rule reports a sentence that contains three or more values of one unit. The severity is info, and the rule applies to Japanese and English documents. The rule reads prose blocks and list items, and it does not read headings, tables, quotations, or code blocks.

A value is a number directly followed by a unit from the table below. For the English units, the singular and the plural count as one unit.

| Language | Units |
|---|---|
| Japanese | `%`, `件`, `回`, `個`, `秒`, `ミリ秒`, `分`, `時間`, `日間`, `か月`, `ヶ月`, `週間`, `倍`, `行`, `語`, `字`, `文字`, `人`, `台`, `本`, `点`, `ms`, `KB`, `MB`, `GB`, `TB`, `MiB`, `GiB`, `TPS`, `QPS`, `円`, `ドル`, `バイト`, `ビット`, `トークン` |
| English | `%`, `percent`, `ms`, `second`, `minute`, `hour`, `day`, `week`, `month`, `KB`, `MB`, `GB`, `TB`, `KiB`, `MiB`, `GiB`, `byte`, `bit`, `times`, `requests`, `users`, `lines`, `words`, `files`, `documents`, `tokens`, `nodes`, `items`, `rows` |

Values of different units are not counted together, and neither are values in different sentences. `%` and `％` are one unit. In contrast, a number that continues an identifier, such as `v1.2` or `abc3`, is not a value, and neither is a URL. The report is placed at the first value of that unit in the sentence.

The message of the rule advises the writer to retain in the sentence only the values that the reader should remember, and to move the other values to a table.

The threshold of three rests on the way of writing of the user and on a measurement. The user explains the important values in prose and leads the reader to a table for the other values. The measurement indicates that human documents rarely put three or more values of one unit in one sentence. The table below lists the share of documents in which the rule is reported.

| Corpus | Written by | Documents | Share of documents with a report |
|---|---|---|---|
| `pro_ja` | People | 798 | 1.1% |
| `native_ja` | People | 223 | 0.4% |
| `adrs_ja` | People | 123 | 2.4% |
| `qiita_ja` | People | 2,158 | 1.3% |
| `zenn_ja` | People | 702 | 0.9% |
| `ai_docs_ja` | AI | 150 | 8.7% |
| `pro_en` | People | 652 | 0.0% |
| `rfcs` | People | 200 | 1.0% |
| `keps` | People | 265 | 1.5% |
| `blog_en` | People | 240 | 2.5% |
| `readmes` | People | 240 | 2.5% |
| `ai_docs` | AI | 200 | 3.5% |
| `ai_columns_en` | AI | 144 | 5.6% |

A rule that reports a document with many values and no table was not adopted. Among the Japanese human documents with five or more values, the share that has a table ranges from 13.8% to 43.8% in the corpora other than `adrs_ja`. The table below lists the corpora at both ends of that range and `adrs_ja`.

| Corpus | Documents with five or more values | Share that has a table |
|---|---|---|
| `pro_ja` | 29 | 13.8% |
| `zenn_ja` | 32 | 43.8% |
| `adrs_ja` | 12 | 83.3% |

The textlint preset does not implement the rule. D-110 records the reasoning.

### Writing guidance

The structural rules also give guidance before writing, in addition to detecting a problem afterwards. `suikou plot` and `suikou brief --doctype` print the structure and the guidance before the writing starts.

A report of a problem tells the writer what to avoid but does not settle what to write. The guidance therefore states, for each section, what the reader wants to know and what to write, together with how to build a paragraph and the rule of stating the conclusion first. The text of the guidance is kept in one place, `structure::writing_rules`.

## Adjusting thresholds

### Global overrides

Only fields explicitly configured in `.suikou/profile.toml` override built-in defaults.
Replacing the entire profile would require duplicating every setting just to modify a single threshold.

```toml
[thresholds."ja.kango_ratio"]
value = 0.55

# Metrics to stop reporting
disable = ["en.simile_marker_per_1k"]
```

Defining a threshold for a metric that has no built-in default requires both `value` and `direction`.
Because either field alone cannot evaluate a pass or fail condition, supplying only one produces an error rather than being ignored silently.

### Per-doctype overrides

A document's purpose changes how metrics apply to it.
For instance, a README serves as an entry point and is less formal than reference documentation.

```toml
[doctype.readme]
reason = "Agreed with the user: an entry point is mostly lists"
rules = ["structure/long-paragraph"]

[doctype.readme.thresholds."ja.kango_ratio"]
value = 0.65
```

The `reason` field records why an override exists so later readers do not have to repeat the same deliberation.
Every built-in adjustment includes a rationale, and a test verifies that none are missing.

The `rules` field suppresses local rules for that doctype.
Whereas numeric metrics can be loosened through threshold adjustments, local rules are either reported or suppressed.

Configuration layers apply in order: the built-in profile, built-in doctype adjustments, project-wide overrides, and project-level doctype adjustments.
Project configuration always takes highest precedence so teams can override any built-in adjustment that does not fit their measurements.

Doctype sections cannot introduce new metrics; only global overrides can add them.
Allowing metrics to be defined per doctype would make it hard to track which criteria apply to which documents.

### Built-in doctype adjustments

Built-in adjustments are defined for `readme`, `design`, and `decision`, derived from measuring the notable open-source corpora in the table below.

| Corpus | Documents |
|---|---|
| English READMEs | 240 |
| Japanese READMEs | 150 |
| Rust RFCs | 200 |
| Published ADRs | 190 |

Under default thresholds, English READMEs trigger warnings at the rates shown below.

| Metric | README | Reference | Ratio |
|---|---|---|---|
| `en.mattr100` | 70% | 15% | 4.7 |
| `en.prose_ratio` | 32% | 11% | 2.9 |
| `en.simile_marker_per_1k` | 74% | 45% | 1.6 |

When a metric triggers on 70% of a genre, it indicates a mismatched threshold rather than a defect in the documents.

| Metric | README (adjusted) | Reference (unchanged) |
|---|---|---|
| `en.mattr100` | 6% | 15% |
| `en.prose_ratio` | 7% | 11% |
| `en.simile_marker_per_1k` | 0% | 45% |

Across 150 Japanese READMEs, adjusted warning rates fall between 0% and 2%.

Formality differences do not shift in only one direction.
Japanese READMEs have a higher kango ratio than the reference corpus—0.62 versus 0.52—because enumerating features and components concentrates Sino-Japanese compounds.
D-41 records this measurement.

The `readme` type does not apply `ja.list_ratio` or `ja.demonstrative_per_1k`. On 201 Japanese READMEs from before 2022-11-30, the default thresholds fire on 59.2% and 32.8%, and the distributions overlap with those of AI documents.

The `column` type applies to casual articles, such as posts on a technical blog or a posting site. The values were chosen on 2,158 Qiita articles and confirmed on 702 Zenn articles.

| Metric | Default | `column` | Qiita after | Zenn after | AI documents at the same value |
|---|---|---|---|---|---|
| `ja.mattr100` | 0.62 | 0.66 | 10.6% | 5.1% | 18.0% |

On 84 articles confirmed to be written by AI, `ja.mattr100` fires on 39.3% at 0.66.

At the default threshold, `ja.mattr100` fires on 48.4% of the Qiita articles. The other metrics use the default values.

The `column` type does not apply `structure/heading-form` or `register/rare-wago`. They fire on 30.6% and 73.9% of the Qiita articles.

For English, the type sets `en.mattr100` to 0.76. On 240 English blog posts from before 2022-11-30, the default of 0.71 fires on 49.6%, and 0.76 fires on 8.8%. Against 144 English articles written by AI, the fire rate is 36.8%. The type does not apply `en.prose_ratio`, which fires on 15.8% of the human articles and 12.5% of the AI articles and so does not separate them. D-73 to D-75 record these measurements.

The `column` type does not apply `maint/time-dependent` either, and neither does the `readme` type.

## Context excerpts in diagnostics

Each diagnostic location displays the matched text first, followed by a narrow surrounding excerpt.

```
- L5:78 Currently｜…e limiting to the public API. Currently, a
```

Placing the match first lets the reader see immediately which word requires editing.
Extracting a fixed prefix from the start of the line would omit matches occurring later in the line and print identical excerpts when multiple matches share a line.

The context window extends fourteen characters to each side in Japanese and twenty characters to each side in English, reflecting the greater information density of Japanese characters.

```
## 書き直しの方針

- 和語の動詞を、同じ意味の漢語の動詞へ置換する（選ぶ→選択する、使う→使用する、確かめる→確認する）。値が閾値を下回れば十分であり、それ以上は置換しない。漢語の動詞にすると意味が変わる動詞と、不自然になる動詞は置換しない
  - 送る ×3 (L9, L41, L54) → 送信する
  - 移す ×3 (L46, L68, L72) → 移動する
  - 入れる ×1 (L27) → 追加する、挿入する
```

The table below lists the metrics that list items and what an item is for each of them.

| Metric | What an item is |
|---|---|
| `ja.wago_verb_ratio` | A native Japanese verb of the verb table that the document uses, with the number of uses, the lines, and after `→` the Sino-Japanese verb or verbs to use |
| `ja.list_ratio` | An unordered list, given as its line range and the start of its first item, with the largest list first. Numbered lists are not listed |
| `ja.topic_shift_ratio` | A sentence whose topic differs from the topic of the sentence before it, with its topic and its line |
| `ja.renyo_per_1k` and `ja.renyo_te_ratio` | A clause that ends in a continuative form before a comma (`〜し、`), with its line. When both metrics are out of range, the clauses are listed once |

For `ja.wago_verb_ratio`, the verbs after `→` are read from the `verbs` section of `skills/ja-style/examples.md`. That section is embedded in the binary, and it is the single source of the replacements.

A metric that is not in the table lists no items. For example, `ja.keishiki_meishi_per_1k` reports that a kind of word is too rare, and the document therefore contains no item to name.

The report lists at most 20 items for one metric and at most 5 lines for one item. The number of items beyond the limit is printed as `N more` (`ほかN件` in Japanese), and the number of lines beyond the limit as `+N`. With `--budget`, the report drops items before it drops metrics.

The form of the items depends on the output format. The Markdown report uses a nested list. The text format prints lines of the form `path: metric - item`. The JSON format adds `items` and `items_omitted` to the metric object, and both are absent when the metric has no item.

A writer changes the words, sentences and lists that the items name. Where an item contains `→`, use the form on its right if it fits the meaning of the sentence. The items do not change the existing rules: do not replace a verb when the replacement changes the meaning, and do not split or shorten sentences to move a metric.

## Golden tests

Expected outputs for each fixture in `tests/golden/input/` are stored under `tests/golden/expected/`.

| File | Purpose |
|---|---|
| `ja_maintainability.md` | Trigger M1 through M7 in Japanese |
| `en_maintainability.md` | Trigger the same maintainability rules in English |
| `ja_prose.md` | Check Japanese document metrics on prose-heavy text |
| `en_prose.md` | Check English document metrics, which require 445 words or more |
| `en_escaped.md` | Check that unescaping changes sentence segmentation |

These expected outputs come from inputs authored specifically for the test suite.
Regression testing against real-world documents runs on the corpus downloaded by `corpus/fetch.sh`, because licensing prevents storing the corpus in the repository.

## Glossary rules

### glossary/defined-name: Names other than the defined one

This rule emits an error when a name registered in `.suikou/defined.toml` is called something else.

Each entry carries the defined name in `name`, the alternative wordings that refer to the same thing in `instead_of`, and the reason behind the choice in `note`. A `note` is printed alongside the finding.

The scope is prose, list items, and headings. Keeping one name for one thing is a question of identifiers rather than of register, akin to a symbol in source code: a reader who meets a different word in a heading has no way to tell that the subject is the same. Body and heading positions join in a single finding.

With no configuration file present the rule reports nothing.

### glossary/variant

This rule emits a warning when a spelling diverges from the canonical form defined in the glossary.

It checks the following.

- Orthographic variants, normalizing `サーバ` to `サーバー`.
- Multi-character calques, normalizing `根因` to `根本原因`.
- Preferred terms: for native verbs that evoke a bodily motion and for words whose meaning is broad, it offers the term to use, such as `除外する` for `外す` and `採用する` for `採る`.
- Nouns that only generated documents use: for short kanji nouns that compress a meaning into one word, it offers the form to use, such as `唯一の参照元` for `正本`.

A noun that only generated documents use is included when at least 4 owners of AI documents and at most 2 owners of human documents use it. The count covers 2,454 owners of human documents and 80 owners of AI documents. For example, 9 owners of AI documents (11.2%) use `正本`, and no owner of human documents uses it. The selection is recorded in D-96 of the decision records.

Among the nouns that do not meet this condition, `実測`, `文言`, `文面`, `入口`, `点検`, `見本`, and `実害` are included on the difference in the share of documents that contain them. The share of documents in which at least one of them occurs is 18 times higher in `ai_docs_ja` than in human documents. The table below gives the counts. The human documents counted are the corpora `pro_ja`, `native_ja`, `zenn_ja`, `qiita_ja`, and `readmes_ja`.

| Documents | Count | With one of the nouns | Share |
|---|---|---|---|
| Human documents | 4,031 | 94 | 2.3% |
| `ai_docs_ja` | 150 | 64 | 42.7% |

The nouns of D-96, `正本`, `撤去`, `改名`, and `新設`, remain in the glossary, and the eleven nouns together fire on 50.0% of `ai_docs_ja`. The following table lists the form that the rule offers for each added noun.

| Reported noun | Offered form | Not reported inside |
|---|---|---|
| `実測` | `計測` | |
| `文言` | `メッセージ` | `本文言語` |
| `文面` | `文章` | |
| `入口` | `エントリーポイント` | `出入口` |
| `点検` | `確認` | |
| `見本` | `サンプル` | `見本市` |
| `実害` | `実際の問題` | |

The built-in glossary does not include `既定`, because product documentation uses it: it occurs in 9.9% of `pro_ja`. A project can add the noun in `.suikou/glossary.toml`, and this repository does, with `デフォルト` as the offered form. D-98 records the reasoning.

Preferred terms share a rule with spelling because both can be expressed as a table of which string to write for one thing. Their grounds differ, however, so the glossary file keeps them apart as `[[term]]` and `[[orthography]]`. The selection procedure and its measurements are in [Writing](writing.md).

The choice between a Sino-Japanese word and a loanword belongs to `register/prefer-katakana`, which prevents two rules from flagging the same location and forcing the reader to inspect duplicate diagnostics.

A one-character kanji entry is not checked by default, because substring matching would match `題` inside `問題`. Only an entry marked `single_kanji = true` is checked, and then only where the characters on both sides are neither kanji nor katakana, that is, where it is not part of a compound. In the built-in glossary this applies to `語`: the rule offers `単語` for `語` standing alone and leaves the `語` inside `漢語` or `語彙` untouched.

The rule inspects prose and list bodies while skipping headings and code.
Because it requires no dictionary, it runs even in builds compiled without one.

### Orthography conventions

The third edition of the JTCA guideline on loanword orthography writes English endings -er, -or, -ar, and -y with a long-vowel mark.

Measured across 4.38 million characters of the reference corpus, real usage aligns with the guideline for -er, -or, and -ar.

| Word | With long-vowel mark | Without long-vowel mark |
|---|---|---|
| サーバー | 591 | 130 |
| ユーザー | 1830 | 328 |
| パラメーター | 158 | 6 |
| クラスター | 1279 | 5 |

The -y ending shows the opposite trend, so each word is settled by corpus measurement rather than derived mechanically from the guideline.

| Word | With long-vowel mark | Without long-vowel mark |
|---|---|---|
| プロパティ | 3 | 870 |
| メモリ | 75 | 402 |
| ディレクトリ | 9 | 227 |
| コンテナ | 95 | 1783 |

Although `コンテナ` derives from an -er ending, usage in this field has settled on the spelling without the long-vowel mark.
