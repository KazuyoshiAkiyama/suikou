---
title: "suikou"
doctype: "overview"
---

suikou is a documentation linter and authoring harness for Japanese and English technical writing.

Technical documents written by generative AI show habits that go beyond word choice. In a section that consists only of bullet points, for example, the document does not say how the items relate to one another, so the reader has to work out the relation alone. The topic also changes from sentence to sentence, so each sentence is correct while the reasoning does not advance from one sentence to the next. suikou detects these habits and returns what the writer needs to turn the document into a document whose reasoning the reader can follow.

Every rule in suikou rests on a measurement or on a written standard, because assumptions about writing style usually fail when the assumptions are tested. The variation of sentence length is widely cited as a sign of AI writing, for example, yet the measurement showed that it overlaps with the range of human writing. Metrics that were measured and not adopted are recorded with the reason, so that the same assumption does not have to be tested again. This documentation is itself written under the rules that it defines.

## Getting Started

Install suikou first; [Install](install.md) covers how to install a different version and how to install by hand. The install script selects the archive for the machine it runs on, verifies the checksum of the archive, and installs the binary in `~/.local/bin`.

```sh
curl -fsSL https://raw.githubusercontent.com/KazuyoshiAkiyama/suikou/main/install.sh | sh
```

Use the commands in the following order when you write a document. Settle the structure before you write, and read the guidance before you write, so that the check runs only once, after the document is written.

```sh
suikou plot docs/design.md --doctype design  # settle the structure before writing
suikou brief --doctype design                # read the guidance before writing
suikou check docs/design.md                  # check what was written
```

Use `review` when a reader is going to review the document. `review` serves the built site and records the comments that the reader places in the browser, each with its position in the source. Uncommitted changes are shown in red, so the reader can see what changed in the document.

```sh
suikou review docs/site --content docs/content
```

## Where to read next

Start with [Writing](writing.md), which covers the writing standards and the writing workflow. If the findings do not fit your documents, read [Tuning](tuning.md), which covers how to set the thresholds from measurements of your documents.

To learn how suikou works, read [Design](design.md). Design starts with the background on the Japanese language and with figures, so the reader needs no knowledge of linguistics. The other documents cover the following content.

- [Metrics](metrics.md): the definition of each metric
- [Decisions](decisions.md): the reason for each decision
- [License](license.md): the license and the third-party material
