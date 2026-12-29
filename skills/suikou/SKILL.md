---
name: suikou
description: Describes the procedure for writing technical documents with suikou, checking them, and applying reviews. Use it when writing a new technical document in Japanese or English, when revising a technical document that is already written, and when applying review comments that a person has placed. Do not use it for novels or advertising.
---

# suikou

Work in the following order. Run the command of each step at the top level of the repository.

## Prepare the suikou command

First, run `command -v suikou`. If the command does not exist, install it with the following command and then continue the work. Do not ask the user to install it manually.

```sh
curl -fsSL https://raw.githubusercontent.com/KazuyoshiAkiyama/suikou/main/install.sh | sh
```

This script verifies the checksum and then places the command at `~/.local/bin/suikou`. If `~/.local/bin` is not in PATH, run the command by its path, `~/.local/bin/suikou`. In an environment where the script cannot select a distribution file, such as Windows, tell the user the reason that the script printed.

## Premises of the work

`check` can judge only the rules that have a yes-or-no answer and the statistics of the entire document. It cannot judge the intent of a paragraph, the relation between sentences, or whether an example is needed. Satisfy these at the time of writing, by following the section "Writing guidelines".

The steps that instruct you to ask the user a question or to obtain the user's approval apply when there is a user who can respond. When there is no user who can respond, do not stop the work: decide by yourself, record the decision and its reason in the plot file, and tell the user in the final report. This case covers an automated run without the user present, a run as a subagent that cannot ask the user questions, and a request that specifies working without confirmation.

## Write a document

1. Choose the document type. If you cannot decide, answer the questions of `suikou doctype`.

   ```sh
   suikou doctype
   ```

2. Create a plot. The section headings and what the reader wants to know in each section are written to `.suikou/plans/`.

   ```sh
   suikou plot docs/guide.md --doctype howto
   ```

3. Write the claim of each section of the plot in one line. In the field `Paragraphs and intent` (`段落と意図` in a Japanese plot), write the intent of each paragraph, chosen from condition, purpose, means, reason, consequence, contrast, comparison, example, and restatement. Ask the user about a section whose claim you cannot write in one line and about a paragraph whose intent you cannot settle. When there is no user who can respond, decide the claim or the intent by yourself, and record the decision and its reason in the plot file.

   ```text
   書けない状態: 設計の背景
   書ける状態:   いまの実装では閾値を文書ごとに変更できない
   ```

4. Show the plot to the user and obtain approval. Do not write the body until the plot is approved. However, when there is no user who can respond, do not stop the work to wait for approval. In that case, confirm that the claims of all sections are recorded in the plot file before you go to the next step, and state in the final report that the plot has not been approved and where the plot file is located.

5. Load the style skill that matches the language of the document. Load the `ja-style` skill for a Japanese document and the `en-style` skill for an English document. This step is required: load the skill every time you write a body, even when you judge that you already know the conventions. In an environment that has the Skill tool, invoke the skill by name with the Skill tool. In an environment without the Skill tool, read `SKILL.md` in the `ja-style` or `en-style` directory, which is at the same level as the directory of the `suikou` skill. When you add a figure, load the `figures` skill in the same way. The following example shows what to load for a Japanese document when the `suikou` skill is in `skills/suikou/`.

   ```text
   With the Skill tool:    invoke ja-style with the Skill tool
   Without the Skill tool: read skills/ja-style/SKILL.md
   ```

6. Read the guidelines. Write the body according to the output.

   ```sh
   suikou brief --doctype howto --lang ja
   ```

7. Write only settled content to the deliverable file. Write the options that were considered, the proposals that were not adopted, values of low certainty, and the grounds for judgments to `.suikou/notes/<same name as the deliverable>.md`.

Do not include the plot and the notes in version control. When you change a heading in the body, update the plot to the same heading.

Some requirements can be met by the instructions of `brief`, and some cannot. Correct the requirements that cannot be met this way after writing, based on the findings of `check`.

| Requirement | Instruction before writing | What to do |
|---|---|---|
| Choice of words | Works | Write according to `brief` |
| Density of the Japanese continuative form (連用中止) | Works | Write according to `brief` |
| Relation words, examples, and restatements | Works | Write according to "Writing guidelines" |
| Ratio of Sino-Japanese words (kango) | Does not work | Replace with established katakana words, based on the findings of `check` |
| Ratio of prose to lists | Moves in opposite directions depending on the instruction | Correct based on the findings of `check` |

The notes are separate to provide a place to write the course of the examination. Without such a place, the course of the examination gets mixed into the deliverable. For example, the observation "the threshold was set to 0.60, but 0.58 also passed" is unnecessary for the reader, but a person who changes the threshold later needs it. Write this kind of record in the notes.

## Writing guidelines

`check` does not judge the following guidelines. Satisfy them at the time of writing, and reread the document afterwards to confirm them. For notation and the choice of words, follow the conventions of the `ja-style` or `en-style` skill that you load in step 5 of "Write a document".

### Give each paragraph an intent

- Put the claim of the paragraph in its first sentence. Make one claim per paragraph.
- For each sentence from the second onward, decide which of condition, purpose, means, reason, consequence, contrast, comparison, example, or restatement it is to the previous sentence, and then write it.
- Where the relation cannot be read from the order of the sentences alone, place a word that indicates the relation (`ただし`, `例えば`, `これにより`, `However`, `For example`, `As a result`). Do not place one in a sentence whose relation can be read.
- Do not rely on a single relation word. When sentences are joined with the same word, every sentence appears to have the same relation.

```text
悪い例: 設定を読む。検査する。
良い例: 設定を読む。これにより検査の対象が決まる。
```

### Carry the topic over from the previous sentence

- When you state a topic in the second or a later sentence of a paragraph, pick it up with a word that appears in the previous sentence or with a word that points back (`この`, `その`, `This`, `These`).
- In Japanese, omit a topic that continues.
- Do not continue with sentences whose topic is absent from the previous sentence. Even if each sentence is correct, the thought does not advance from sentence to sentence.

### Show the line of thought

Apply this to document types whose purpose is explanation, such as design, decision record, and overview. Do not apply it to procedures, references, or skills.

- Put a concrete example after an abstract claim.
- Put a restatement in other words after a dense claim.
- Write the reason that led to the conclusion as well as the conclusion.
- Put examples and restatements only where the reader needs them. Do not add sentences to meet a ratio.

### Do not cut sentences short

- When you split a sentence to reduce the Japanese continuative form (連用中止), restore the order or causation that the split removed, with a subordinate clause or a relation word.
- Do not shorten a sentence by removing a clause that states a reason or a condition. In text made of a row of short sentences, the relations cannot be read.
- Do not make shortening the document a goal.

### Remove redundancy

- Remove words that only support the sentence and have no meaning of their own. Change `検査を行う` to `検査する`, and `in order to` to `to`.
- Retain the words that carry meaning and the clauses that state a reason or a condition.
- Do not pack meaning into a single word. Do not coin words.
- Do not replace mechanically. Confirm for each case that the replacement does not change the meaning.
- Do not settle a finding by deleting the reported word. When `切り替え` in `切り替えの方式` is reported, replace it with another word, as in `ローテーションの方式`. If `方式` loses its modifier, the reader cannot tell what it is a method of.

### Call the same thing by the same word

- Decide on one word for one thing, and use it to the end of the document. If you use a different word, the reader takes it as a different thing.
- For a name that the project has defined, use the notation registered in `.suikou/defined.toml`.

### Leave out what the reader does not need

- Do not write the progress of the work, the proposals that were tried, or what verification revealed in the deliverable. Write them in the notes or the decision record.
- Do not use expressions that depend on the time of writing. State a time by a date in the Western calendar or a version number. Such an expression may be used when the reference date is shown in parentheses at the beginning or the end of the document, or directly after the expression.
- Do not write the total number of items in the prose. The text no longer matches when items are added or removed.

## Check and correct

1. Run `check` once.

   ```sh
   suikou check docs/guide.md
   ```

2. Read both "Rewriting policy" and "Places to fix" in the output (「書き直しの方針」 and 「直す箇所」 in Japanese output). The policy describes the tendency of the entire document, and the places are individual findings with a line and a column.

3. Correct all findings together in one pass. Do not correct them one at a time and repeat `check`. When findings are corrected one at a time, the correction of one finding produces another. For example, if you read only the finding on the ratio of Sino-Japanese words (kango) and replace them with native Japanese words (wago), a finding on native Japanese words appears. If you read the list before correcting, you can choose a word that falls under neither. Do not rewrite the entire text from the policy alone, and do not make partial corrections from the places alone. Correct a finding that starts with `structure/` by adding or deleting a section or by splitting a paragraph.

4. Run `check` only one more time to confirm the result. The document passes when it has 0 errors and 0 warnings. Count them with the following command. To judge by the exit code, add `--fail-on warning`. Without it, the exit code is 0 even if warnings remain.

   ```sh
   suikou check docs/guide.md --format text | grep -c ':[0-9]*:[0-9]*:'
   ```

## Rewrite a finished document

Before rewriting, load the style skill in the same way as in step 5 of "Write a document". Load the `ja-style` skill for a Japanese document and the `en-style` skill for an English document. This loading is required: load the skill every time you rewrite, even when you judge that you already know the conventions.

When you rewrite, follow these conventions.

- Do not make shortening the document a goal.
- When you split a sentence to reduce the Japanese continuative form (連用中止), restore the relation between the sentences with a subordinate clause or a relation word.
- Before you delete a section or a paragraph, confirm whether the description does not match the implementation or is unnecessary for the reader. Correct a description that does not match so that it matches the implementation, and retain the reasons and conditions that the reader needs.
- Compare the number of characters in the prose and the average sentence length before and after the rewrite. If the average sentence length has dropped, restore the relations of the sentences that were split.

## Keep revision state in a file when revising more than once

When revising the same document takes two or more rounds — review cycles, added comments, work spanning sessions — keep the state of the revision in a file instead of relying on the conversation history. Earlier drafts and earlier critiques left in context pull judgment toward superseded wording, and each additional round drifts further in style and content.

1. Before the first round, create a state file at `.suikou/revision/<document-name>.md` in the repository that holds the document. Keep it out of version control.

   ```markdown
   # Revision state: docs/guide.md

   ## Original
   <Path to the document before revision. Do not modify the original.>

   ## Settled decisions
   - Use "configuration file" for 設定ファイル throughout (2026-12-29, user's instruction)

   ## Open comments
   - [ ] The procedure in section 3 does not match the implementation

   ## Check record
   - Round 1: check reported 12 findings, 0 after the fix
   ```

2. In each round, read the original, the current draft, the state file, and the output of `suikou check` before revising. Do not read earlier drafts or earlier critiques. The only history that counts is what the state file records under "Settled decisions".

3. Update the state file in every round. Add each new decision to "Settled decisions", remove resolved items from "Open comments", and record the finding count under "Check record". Give each decision a one-line reason. A decision without a reason is easily overturned in a later round.

4. The revision is done when no comments remain open, `suikou check` reports zero findings, and the diff from the previous draft covers only responses to comments. Once these conditions hold, stop revising. If three rounds pass without meeting them, report the situation to the user before continuing. When the finding count does not fall across rounds, the problem sits in the comments or the decisions, not in the wording.

5. Delete the state file when the revision ends. A leftover file makes the next revision read stale decisions as instructions for the current document.

## Confirm the intent directly after writing

Register the JSON that `suikou hook config` prints under `PostToolUse` in `.claude/settings.json`.

```sh
suikou hook config
```

After registration, the positions of paragraphs that have more than one sentence are printed directly after you write Markdown. For each paragraph printed, confirm what each sentence from the second onward is to the previous sentence, and place a relation word only in a sentence whose relation cannot be read. For the design, decision record, and overview document types, also confirm whether there are places where an example or a restatement can be added. Do not change a paragraph to which this does not apply.

This hook does not make a judgment. The absence of a relation word is not an error in itself, and many paragraphs in documents written by people have none. Do not treat the printed positions as findings and add relation words to every paragraph.

## Receive a review by a person

In addition to the documents of the documentation site, the review covers documents outside the document tree, such as the README and `SKILL.md`. Therefore, create a working tree that contains both before you serve it.

1. Create the working tree. For `--section`, list a heading for the table of contents followed by the documents outside the tree. In a repository that uses Zensical, use `review_tree.py` in the directory of this skill. The following example is the command when the skill is in `skills/suikou/`. If you added the skill to another directory, adjust the path of `review_tree.py` to that directory.

   ```sh
   python3 skills/suikou/review_tree.py --config docs/zensical.toml --out .suikou/review-site \
       --section "ドキュメントツリー外（日本語）" README.md CLAUDE.md skills/suikou/SKILL.md skills/ja-style/SKILL.md \
       --section "Outside the tree (English)" README.en.md skills/en-style/SKILL.md
   ```

2. Build the working tree and then serve it. Serve a rewritten document before you commit it, because uncommitted changes are displayed in red.

   ```sh
   (cd .suikou/review-site && zensical build)
   suikou review .suikou/review-site/site --content .suikou/review-site/content
   ```

3. When the user has finished placing comments, read the records.

   ```sh
   suikou review --list --content .suikou/review-site/content
   ```

4. Read `file`, `quote`, and `body` of each record and correct the source text. `file` is the source path, such as `README.md` or `docs/content/ja/design.md`, so make the correction in the source file. Identify the position by `quote`. Treat `line` as the starting point of the search, because correcting one record shifts the lines after it.

5. For a record whose position is `?`, show the user the candidate line numbers and ask which one it refers to.

6. Move the records that you have applied to `.suikou/review/done/`.

Do not include the working tree in version control. If there is no document to review outside the tree, omit step 1 and serve the output of the documentation site as it is.

```sh
suikou review docs/site --content docs/content
```

In a repository that uses a generator other than Zensical, create the structure of step 1 manually.

1. In a working directory, place symbolic links to each file in the document directory. Do not use links to directories.
2. In the same directory, place symbolic links to the documents outside the tree.
3. Copy the configuration of the generator to the working directory, and add the documents of step 2 to the table of contents.
