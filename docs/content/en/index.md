---
title: "suikou"
doctype: "overview"
---

suikou is a documentation linter and authoring harness for Japanese and English technical writing.

Technical documentation produced by generative AI shows habits that go beyond word choice. In a section built entirely out of bullet points, for example, nothing in the text says how the items relate to one another, so the reader has to work that out alone. Topics also change from sentence to sentence, leaving prose in which each sentence is correct while the thinking never advances from one to the next. suikou detects these habits and returns what a writer needs in order to turn the document into one whose reasoning a reader can follow.

Every rule rests on a measurement or a written standard, because assumptions about writing style usually fail when they are tested. The coefficient of variation of sentence length is widely cited as a sign of AI-generated text, for example, yet measurement showed that it overlaps with the human range. Metrics that were examined and not adopted are recorded with their reasons, so that the same hypothesis does not have to be tested again. This documentation is itself written under the rules it defines.

## Getting Started

Install suikou first; [Install](install.md) covers choosing a version and installing by hand. The following script picks the build that fits the machine it runs on, verifies the checksum, and places the binary in `~/.local/bin`.

```sh
curl -fsSL https://raw.githubusercontent.com/KazuyoshiAkiyama/suikou/main/install.sh | sh
```

Use the commands in the following order when writing. Settling the structure before the prose and reading the guidance before writing leaves the check to be run only once, at the end.

```sh
suikou plot docs/design.md --doctype design  # settle the structure before writing
suikou brief --doctype design                # read the guidance before writing
suikou check docs/design.md                  # check what was written
```

Use `review` when a person is going to read the result. The command serves the built site and records the comments a reader places in the browser together with their positions in the source. Uncommitted changes are shown in red, so the reader can see what changed while reading.

```sh
suikou review docs/site --content docs/content
```

## Where to read next

Start with [Writing](writing.md), which gathers the authoring standards and procedures. If the findings do not suit the nature of your documents, go on to [Tuning](tuning.md), which covers deriving thresholds again from your own measurements.

To learn how suikou works, read [Design](design.md). It opens with the Japanese-language background and the figures it rests on, so no knowledge of linguistics is assumed. Exact metric definitions are in [Metrics](metrics.md), the reasoning behind each decision is in [Decisions](decisions.md), and the terms of distribution and third-party material are in [License](license.md).
