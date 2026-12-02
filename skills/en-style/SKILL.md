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

## The lead and the headings

The first paragraph makes the subject its grammatical subject and says what the subject is. It does not open on background, intent, or history.

```markdown
suikou is a linter and authoring harness for Japanese and English technical writing.
```

Do not number headings. Let a reader who follows the headings alone see the line of the document.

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
| conduct an analysis of the data | analyze the data |
| make a decision | decide |
| provide support for | support |
| perform an inspection | inspect |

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

## Expressions to avoid

- Do not use words that depend on the moment of writing: `currently`, `latest`, `recently`, `so far`, `in the future`, `for now`. Give a year or a version in the same sentence, or write the condition in place of the moment: not `currently A` but `A when B`.
- Do not use a metaphor. Where a comparison helps, mark it as one with `like` or `for example`.
- Do not leave the state of the work, or what turned out on trying something, in the body. Move it to the decision record.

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
