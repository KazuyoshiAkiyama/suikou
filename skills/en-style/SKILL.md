---
name: en-style
description: Gives the conventions and the verification steps for the style of English technical documents. Use it when writing an English technical document and when revising a finished one. Do not use it for Japanese documents, fiction, or advertising copy.
---

# en-style

Write English technical documents by the conventions below. The measurements behind each convention are in "Evidence for the conventions" at the end.

## Verify what was written

After writing, verify the document in this order.

1. Run `suikou check`.

   ```sh
   suikou check docs/guide.md --lang en --format json
   ```

2. Confirm that there is no error and no warning. Read each info as a reference. To judge by the exit code, add `--fail-on warning`. Do not judge by the default exit code, which is 0 while warnings remain.

   ```sh
   suikou check --fail-on warning --quiet --lang en docs/guide.md
   ```

3. Reread the document for the conventions that `check` does not verify: the lead says what the subject is, later sentences show their relation to the one before, and no clause that gives a reason was cut to shorten a sentence. A passing `check` does not show that every convention is met.

4. If findings remain, read the whole list, fix them in one pass, and go back to step 1.

## Values to meet

| Item | Value to meet | Verified by |
|---|---|---|
| Lexical variety | 0.71 or less | `en.mattr100` |
| Share of prose | 0.65 or more | `en.prose_ratio` |
| Example and comparison markers | 0.8 or more per thousand words, in a document of 1,250 words or more | `en.simile_marker_per_1k` |
| Sentences in a paragraph | 6 or fewer | `structure/long-paragraph` |

Call one thing by one name to keep the lexical variety down. Do not vary a term for the sake of style: the reader cannot tell that two words mean the same thing.

Do not add sentences to meet a value. A document padded to move a ratio carries sentences the reader does not need.

## Reading the examples and the record of examined words

`examples.md`, in the directory of this skill, is the record of the words and forms that were examined, with one section for each convention that refers to it. The record states which word is replaced by which, which words were examined and left unchanged, and the counts behind each decision. It exists to prevent the same discussion about a word from being repeated.

Read a section when you apply a convention that names a key and the examples in `SKILL.md` do not settle the case, and also before you propose a replacement for a word. A section starts at a heading of the form `## key: title`. To read one, open `examples.md`, search for the heading of the key, for example `## verbs:`, and read the section under that heading. Do not load the entire file.

When a new word is examined, add the result to the matching section of `examples.md` and not to `SKILL.md`.

## Writing out the meaning

Do not compress information too far. Write descriptively: state the thing, what it does, and how it relates to other things, in words the reader can read without decoding. This convention is a general one, and the following conventions are typical cases of it.

- A noun without the modifier that identifies it, such as `the method` for `the rotation method`, is the most typical case. "Expressions to avoid" covers it.
- A run of short sentences, made by cutting the clauses that give a reason or a condition, is a second case. "Keeping sentences whole" covers it.
- A list of conclusions without the reasoning and the example that lead to them is a third case. "Showing the line of thought" covers it.

Separate the language of thinking from the language of writing. The short labels, abbreviations and coined names that a writer uses in notes, in a conversation or in reasoning are for the writer, and the reader was not present when they were coined. Before a sentence goes into the document, replace each such label with the description of what it stands for.

When writing or revising, check for each noun and each label whether a reader who did not take part in the work can tell what it refers to from the document alone. If the reader cannot, write the description. When a description is long and is needed repeatedly, define a term once at its first occurrence and then use that one term. This convention does not call for padding. Descriptive means that the meaning is written out, and a word that only supports a sentence and has no meaning of its own is still removed, as "Cutting the scaffolding" specifies. The measurements of short sentences and of documents without an example are in "Links between sentences" in the evidence.

## The lead and the headings

The first paragraph makes the subject its grammatical subject and says what the subject is. It does not open on background, intent, or history.

```markdown
suikou is a linter and authoring harness for Japanese and English technical writing.
```

Do not number headings, except in a design document or a specification (document type `design`), where numbering the section headings is recommended. Let a reader who follows the headings alone see the line of the document.

## Building a paragraph

1. Put the claim of the paragraph in its first sentence.
2. Keep one claim to a paragraph. Start another paragraph for another claim.
3. From the second sentence on, reread each sentence. Where its relation to the sentence before is not plain, open it with a word from the table below, or pick the subject up with a word that points back (`This`, `These`, `It`).

| Relation | Opening | Example |
|---|---|---|
| Condition | If, When | When a threshold is exceeded, record the measured value as the ground |
| Purpose | To | To keep the positions, the removed region is replaced with newlines |
| Reason | because (as a clause) | The dictionary is not bundled, because the order of its features changes |
| Consequence | As a result, Therefore | As a result, the same judgment is not split across two places |
| Concession | However | However, a pair whose meaning changes by field is left out |
| Contrast | In contrast | In contrast, the English path does not consult the tokenizer |
| Example | For example, For instance | For example, `256` splits into three tokens |
| Restatement | That is, In other words | That is, the upper limit depends on the size of the corpus |

Add an opening only where the relation is not already plain. The table fixes which words to use; it is not a reason to open more sentences with one.

Do not lean on one causal word. A run of sentences joined with `Therefore` alone flattens the prose.

## Keeping sentences whole

Do not break the text into short sentences. Keep the clause that gives the reason or the condition.

```text
Before:  Read the config. Run the check.
After:   Read the config, which fixes what the check covers.
```

When a finding is cleared by splitting a sentence, restore the order or the cause that the split removed, with a subordinate clause or a relation word.

## Showing the line of thought

In the design, decision, and overview document types, write the path to the conclusion as well as the conclusion. Do not apply this to how-to guides and references.

- Follow an abstract claim with an example.
- Follow a dense claim with a restatement in other words.
- Where operations follow one another, say what the second is to the first.

Put an example or a restatement only where the reader needs one. Do not add `for example` to a sentence that is plainly an example already.

## Cutting the scaffolding

Remove the words that only hold a sentence up, and keep the words that carry its meaning. Do not coin a term to pack meaning into fewer words.

| Wordy form | Condensed form |
|---|---|
| `conduct an analysis of the data` | `analyze the data` |
| `make a decision` | `decide` |

The full table is in the `wordy` section of the examples.

Leave a phrase alone where the shorter form changes the meaning. Read each case; do not replace by pattern.

## Drawing on sentence patterns

When the build of a sentence is not settled, and when revising a sentence, look at the sentence patterns. Each pattern is one that people use often in technical documents, given with its function, an example, and its effect.

```sh
suikou brief --doctype howto --lang en --detail detailed
```

Decide first what the sentence has to do: state a condition, a purpose, a consequence, an example, or a pointer to the detail. Then pick the pattern with that function. For example, an instruction that applies to some readers only takes the form `If you …, …`.

A pattern is not a requirement. Use one only where it fits, and do not repeat one pattern within a paragraph, because the repetition flattens the prose.

The same output has a section named "Headings to draw on". It lists the forms of headings and titles that people use often in technical documents. Pick a heading by what the section holds. Use only the headings the document needs.

## Lists

- Introduce every list with a sentence that stands on its own. Do not let the lead-in continue grammatically into the items.
- Keep the grammatical ending of every item in one list the same.
- Do not state the number of items in the prose. `The following three points` breaks when an item is added.
- Do not close an enumeration with `etc.` or `and so on`. If the list is not exhaustive, say so in the lead-in.
- Write a sequence of three or more steps, phases or stages as a numbered list, with one step, phase or stage in each item. Do not join them with arrows, as in `device → gateway → controller`, and do not pack them into one sentence separated by commas.
- Leave that numbered list in place when `suikou check` reports `en.prose_ratio`. In that case, turn the other lists, such as unordered lists of attributes or reasons, into prose.
- Put the values in a table when a passage presents several values of the same kind, such as a comparison across items, the values before and after a change, or a breakdown. In the prose, state only the values that the reader should remember and what the table contains, and leave one or two values in the sentence without a table.

## Expressions to avoid

- Do not use words that depend on the moment of writing: `currently`, `recently`, `so far`, `in the future`, `for now`. Give a year or a version in the same sentence, or write the condition in place of the moment: not `currently A` but `A when B`. These words may be used when the document shows, in parentheses, the date that they are measured from at its beginning, at its end, or directly after the word.
- Do not use a metaphor. Where a comparison helps, mark it as one with `like` or `for example`.
- Do not leave the state of the work, or what turned out on trying something, in the body. Move it to the decision record.
- Do not describe what software does with conversational words. AI documents written without guidance use these words far more often than human technical documents do. The table below lists the frequent ones, and the full table is in the `verbs` section of the examples. Keep the conversational word where the replacement would change the meaning.

| Conversational | Use |
|---|---|
| `keeps` | `retains`, `maintains`, `preserves` |
| `holds` | `contains`, `stores` |
| `says` | `states`, `specifies`, `indicates` |
| `shows` | `displays` |
| `gives` | `provides` |

- Do not use a noun without the modifier that identifies it. `The rotation method` shortened to `the method` leaves the reader asking which method. When a word in the modifier is reported, replace that word and keep the modifier.

## When a threshold does not fit

Where a threshold does not fit the documents, write the measured value as the ground in `.suikou/profile.toml` and leave the background in `reason`. Do not adopt the output of `suikou baseline` as it is: it finds the boundary of outliers, and with few samples it gives a value far beyond the largest one measured.

For a casual article, declare the `column` document type. It raises `en.mattr100` to 0.76 and does not apply `en.prose_ratio`.

## Evidence for the conventions

The measurements the conventions rest on are given here. Read them when a convention is hard to apply and when one is to be changed. The scripts are in `research/coherence/` of the suikou repository, and the reasoning is in D-43, D-62 to D-67, and D-74 of the decision record.

### Lexical variety and prose

`en.mattr100` ranges from 0.58 to 0.69 in human corpora and from 0.72 to 0.82 in AI output. `en.prose_ratio` ranges from 0.66 to 0.97 in human writing and from 0.31 to 0.56 in AI output.

### Links between sentences

| Measure | Reference docs | Rust RFCs | ADRs | READMEs | AI documents |
|---|---|---|---|---|---|
| Later sentences opening with a relation word or a word that points back | 38.2% | 46.5% | 29.5% | 18.6% | 13.4% |
| Examples per thousand words (mean) | 4.10 | 2.71 | 1.64 | 1.43 | 0.70 |
| Documents with no example | 8.3% | 7.7% | 54.5% | 35.4% | 58.1% |
| Sentences of eight words or fewer | 9.4% | 8.3% | 9.5% | 16.9% | 17.1% |

READMEs written by people sit close to AI documents on every row. These measures are therefore guidance and not `check` rules.

### The lead

Across 831 lead paragraphs of READMEs, Rust RFCs, ADRs, and the reference corpus, none opened on background, intent, or history. Of 240 READMEs from well-known open source, 78% carry a lead paragraph, and its median length is 121 characters.

### Wordy forms

Wordy forms such as `in order to` and `there is` are rarer in AI documents than in human ones. Removing them is advice for a draft that overuses them, and their presence is not a mark of AI writing.

### Lists

The convention for sequences follows the Google developer documentation style guide, which specifies a numbered list for sequential steps ([Lists](https://developers.google.com/style/lists)).

### Conversational words

The table of conversational words rests on counts in 652 human documents (`corpus/cache/pro_en`) and 200 AI documents (`corpus/cache/ai_docs`). For example, `says` and `states`, `specifies` or `indicates` appear 42 and 1,388 times in the human documents, and 529 and 97 times in the AI documents. A pair is in the table when the human documents use the word on the right in at least 75% of the cases and the AI documents in at most 50%, or when the AI documents use the conversational word at least four times as often per word as the human documents. `gets`, `needs`, `lets`, `checks` and `starts` are not in the table, because the human documents use them as often as the AI documents do. The procedure is in `research/lexshift/plain_verbs_en.py` of the suikou repository, and the history is in D-92 of the decision record.
