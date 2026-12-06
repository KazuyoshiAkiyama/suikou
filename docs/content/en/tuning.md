---
title: "Tuning"
doctype: "howto"
---

Tuning suikou means measuring your own documents and setting each threshold at the value that fits those documents. Tuning does not mean changing a threshold to a value you prefer.

The difference shows in the procedure. When the kango ratio produces many findings, for example, changing the threshold from 0.42 to 0.50 removes the findings, but that change moves the threshold without measuring where your documents are. In tuning, you measure the corpus first, check where the median of your documents falls in the human range, and set the threshold from that measurement.

## Prerequisites

Before you change a setting, run `suikou check` on the documents. The layer that reports a finding decides which settings file you edit.

```sh
suikou check docs/*.md --format text
```

Judge the result by the number of findings. The default exit code is 1 only when an error is present and stays 0 while warnings remain, so the default exit code alone hides the warnings. To judge warnings by the exit code as well, add `--fail-on warning`.

```sh
suikou check docs/*.md --format text | grep -c ':[0-9]*:[0-9]*:'
```

## What suikou inspects

The check is divided into layers, and each layer has its own settings.

| Layer | What the layer inspects | What the layer reports | Examples |
|---|---|---|---|
| Local rules | Wording inside a line | The position and how to fix it | `maint/list-lead-in`, `register/rare-wago` |
| Document metrics | Statistics of the whole document | An instruction for the revision | `ja.kango_ratio`, `ja.topic_shift_ratio` |
| Structure rules | Which sections exist, and their order | The section that is missing | `structure/missing-section` |

A local rule reports a position, so the position shows where to fix the document. A document metric has no position; in place of the measured value, the metric reports an instruction for the revision. A structure rule applies only to a document that declares a document type.

The definition of each metric is in [Metrics](metrics.md), and the role of each layer is in [Design](design.md).

## Where the built-in thresholds come from

Each built-in threshold comes from measurements of documents by professional writers, and each threshold is set between the human range and the AI range.

The ratio of renyo to te-form is an example. The range of this ratio for human documents is separate from the range for AI documents.

| Type of document | Ratio of renyo to te-form |
|---|---|
| Documents written natively by people | 2.00 |
| Human translation | 1.79 |
| AI documents | 3.62 to 15.94 |

The threshold of 3.0 is a value between the two human values and the AI range.

A threshold that is changed by feel loses this separation between human documents and AI documents. Before you change a threshold, measure your own corpus and use that measurement as the reason for the change.

The measurements for each metric are in [Metrics](metrics.md). The metrics that were measured and not adopted are recorded with the reason under `[rejected]` in `corpus/baselines.toml`.

## What you can change

The purpose of the change decides which setting you edit.

| What you want to change | Setting |
|---|---|
| A threshold for all documents | `[thresholds]` in `.suikou/profile.toml` |
| A threshold for one document type | `[doctype.<type>]` in `.suikou/profile.toml` |
| Turn a metric off | `disable` in `.suikou/profile.toml` |
| Turn a local rule off for one document type | `rules` under `[doctype.<type>]` |
| Fix the name of something the project defines | `.suikou/defined.toml` |
| Add a spelling rule, or cancel a built-in spelling rule | `.suikou/glossary.toml` |
| Allow the terms of a field | `.suikou/terms.toml` |
| Assign a document type to a document | `[paths]` in `.suikou/structure.toml` |

You do not copy the whole profile. Only the settings you write replace the built-in settings.

A setting for one document type is written as follows.

```toml
[doctype.readme]
reason = "An entry-point document, made mostly of lists"
rules = ["structure/long-paragraph"]

[doctype.readme.thresholds."ja.kango_ratio"]
value = 0.65
```

Write the reason for the change in `reason`. When the reason is recorded, a person who reads the setting later does not have to repeat the same measurement. A test confirms that every built-in setting for a document type has a reason.

The format of the settings file and the order in which settings apply are under "Adjusting thresholds" in [Metrics](metrics.md). How the glossary files divide their roles is in [Writing](writing.md).

## How to tune

### Calibrate from a corpus

`suikou baseline` computes each threshold from the measurements of the corpus you give it.

```sh
suikou baseline docs/ --lang ja > .suikou/profile.toml
```

A metric that cannot be calibrated is left out of the output, and the reason is printed to standard error. Two kinds of metric are affected.

- A metric with too few samples.
- A metric whose computed threshold falls outside the range of the metric, so that the metric would never fire.

The output does not fill such a metric with 0 or with a placeholder value, so no threshold without a measurement enters the settings.

### Check the firing rate

When a metric fires on 70% of the documents, suspect that the threshold does not fit the documents, not that the documents are poor.

The following table shows the firing rate of the built-in thresholds on the READMEs of 240 well-known open-source projects.

| Metric | README | Reference corpus |
|---|---|---|
| `en.mattr100` | 70% | 15% |
| `en.prose_ratio` | 32% | 11% |

The READMEs have a different distribution from the reference corpus, and this difference in the firing rate is the reason why each document type has its own thresholds. You can count the firing rate on your own corpus with the following command.

```sh
for f in docs/*.md; do suikou check "$f" --format text; done | grep -oE 'ja\.[a-z_]+' | sort | uniq -c
```

### Find the cause of a high firing rate

A high firing rate has more than one possible cause, and each cause has its own check and its own fix.

| Cause | How to check the cause | Fix |
|---|---|---|
| The document is too short for the metric | Count the firing rate by word-count band | Set a lower bound on length for the metric, for every document type |
| The distribution differs by document type | Compare the firing rate of each document type | Change the threshold for that document type |
| The distribution is too wide for a threshold | Read the report of `suikou baseline` | Do not apply the metric to that document type |

Do not assume from the start that the document type is the cause. When the cause is something else, the same defect remains in the other document types. The density of simile markers, for example, looked like a difference between document types, but the cause was the length of the document, and a lower bound on length for every document type fixed it. D-43 in [Decisions](decisions.md) records the details.

### Apply one change at a time

Measure the firing rate again after each change to a setting. When you change several settings at once, you cannot tell which change produced the result.

### Leave info findings out of the pass criterion

A document passes when the document has no error and no warning. A reference metric such as the kango ratio is reported at the info level; an info finding shows a tendency and is not something to reduce to zero.

## Changes to avoid

### Do not minimize a metric as a goal

An attempt to bring the kango ratio close to zero by replacing words with native Japanese verbs made the style worse. To lower the kango ratio, use an established loanword, not a native verb. D-27 in [Decisions](decisions.md) records the details.

The same happens with examples and restatements. Adding sentences to reach a share of examples only adds sentences that the reader does not need, and the document does not improve.

### Do not turn a metric off only to remove findings

Listing every metric under `disable` removes the findings, but the problems in the documents are then no longer detected either.

For a metric with a high firing rate, find the cause first. When a metric is turned off without finding the cause, the same defect remains in the other documents.

### Do not replace a word by feel

Count how often a word occurs in the reference corpus before you choose a replacement for a word in a finding. In four million characters of professional Japanese writing, for example, `読み手` does not occur at all and `読者` occurs 13 times, and this difference cannot be known without counting.

The procedure for choosing a word is under "Fixed evaluation order" in [Writing](writing.md).

## Verify the results

After you change a setting, run the check on the same corpus again.

```sh
for f in docs/*.md; do suikou check "$f" --format text; done | grep -c ':[0-9]*:[0-9]*:'
```

A firing rate of about 10% means that the threshold fits the documents. A metric whose firing rate stays at 70% is not a problem of the threshold value; the cause of the firing rate has not been found yet.

When the number of findings becomes zero, check the opposite problem, that too much has been turned off. The number of lines under `disable` and `rules` in `.suikou/profile.toml` shows how much has been turned off.
