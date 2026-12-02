---
title: "License"
doctype: "notice"
---

# License and third-party material

This page states the terms suikou is distributed under and lists the third-party material inside this repository. The same content sits in `NOTICE.md` at the root of the repository.

## License

suikou is dual-licensed under MIT and Apache-2.0. The texts are in `LICENSE-MIT` and `LICENSE-APACHE`.

The npm package `packages/textlint-rule-preset-tech-maintainability` is produced here, and its only dependency is `kuromojin`.

## Third-party material

### The test fixture

The HTML under `crates/suikou-cli/tests/fixtures/zensical/site/` is output that Zensical 0.1.4 generated from the Markdown in `content/`. It is kept so the tests can prove that `suikou review` handles the output of a real generator.

That HTML carries two pieces of third-party material.

- Markup emitted by Zensical's templates. [Zensical](https://zensical.org/) is under the MIT License, Copyright (c) 2025-2026 Zensical and contributors.
- Lucide icons, expanded inline as SVG. [Lucide](https://lucide.dev/license) is under the ISC License, Copyright (c) 2026 Lucide Icons and Contributors. The fixture includes `search`, which appears in the list of icons derived from Feather, so the MIT License and Copyright (c) 2013-present Cole Bemis apply to it as well.

Neither license restricts commercial use. The only condition either one places is that the copyright notice and the permission notice travel with every copy, so both texts are reproduced in `crates/suikou-cli/tests/fixtures/zensical/NOTICE.md`.

No stylesheet or script file is included in the fixture.

### The calendar conversion

`civil_from_days` in `crates/suikou-cli/src/review/store.rs` follows the calendar algorithm Howard Hinnant published at <https://howardhinnant.github.io/date_algorithms.html>, which that page offers for free use.

## Not included

### The reference corpora

The measured values in `corpus/baselines.toml` come from documents in the repositories listed below. Those documents are not part of this repository: `corpus/fetch.sh` downloads them into `corpus/cache/`, which `.gitignore` excludes.

| Source | Role |
|---|---|
| torvalds/linux (Documentation) | English reference |
| rust-lang/book | English and its Japanese translation |
| django/django | English reference |
| google/eng-practices | English reference |
| awsdocs/amazon-s3-userguide | English reference |
| awsdocs/aws-cloudformation-user-guide | English reference |
| kubernetes/website | Japanese translation |
| vuejs-translations/docs-ja | Japanese translation |
| kaityo256/sevendayshpc | Japanese original writing |
| kaityo256/python_zero | Japanese original writing |
| future-architect/coding-standards | Japanese original writing |
| kaityo256/github | Japanese original writing |
| asciidwango/js-primer | Japanese original writing |
| azu/JavaScript-Plugin-Architecture, azu/promises-book | Japanese original writing |
| dwango/scala_text | Japanese original writing |
| hatena/Hatena-Textbook | Japanese original writing |
| mixi-inc/iOSTraining, mixi-inc/AndroidTraining, mixi-inc/JavaScriptTraining | Japanese original writing |
| cookpad/styleguide | Japanese original writing |

Only the statistics computed from them are recorded in `corpus/baselines.toml`. No passage is reproduced. `corpus/phrases/ja.toml` records only set phrases of seven morphemes or fewer that at least five owners share. `corpus/phrases/en.toml` records, under the same condition, only sentence openings of four words or fewer. `corpus/frames/ja.toml` and `corpus/frames/en.toml` record only sentence patterns in which a placeholder replaces the specific words. Check each repository at its source for its own license.

`research/corpus/fetch_native_ja.py` fetches the Japanese original writing as it was at a commit before 2022-11-30. `research/corpus/fetch_pre_llm_ja.py` finds design documents, how-to guides, and overviews with GitHub code search and fetches their content at a commit before the same date. `research/corpus/fetch_spec_pdf_ja.py` fetches specifications and guidelines that organizations publish as PDF files. The sources are the public pages of the ECHONET Consortium, the Digital Agency of Japan, the Information-technology Promotion Agency (IPA), and SESSAME, and only documents whose PDF creation date precedes the same date are kept. `corpus/headings/` records only the forms of headings and titles.

`research/corpus/fetch_snowball_ja.py` fetches documents from known owners, `research/corpus/fetch_qiita_ja.py` fetches Qiita articles, and `research/corpus/fetch_zenn_ja.py` fetches Zenn articles. `research/corpus/fetch_typed_ja.py` looks for Japanese decision records and design documents through the repository search. The Qiita articles come from the search API and are limited to those last updated before 2022-11-30. `research/corpus/fetch_ai_columns_ja.py` and `research/corpus/fetch_ai_columns_en.py` fetch Japanese and English articles written by AI, and `research/corpus/fetch_blog_en.py` fetches English blog posts. The sources of the documents fetched this way are recorded in `provenance.tsv` under `corpus/cache/` on each fetch and are not part of this repository.

### Prior work the rules draw on

The vocabulary policy in `glossary/` draws on the norms of [yomiyasu](https://github.com/nanaism/yomiyasu) (MIT License, Copyright (c) 2026 nanaism). None of its wording is reproduced; only the shape of the judgement was taken, and the entries were written here. The account is in `glossary/README.md`.

`research/translationese/` records measurements of the rules of [coji/natural-japanese](https://github.com/coji/natural-japanese) (MIT License, Copyright (c) 2026 coji) against the criteria used here. None of its implementation is incorporated.

Translations were verified with [PLaMo Translate](https://github.com/pfnet/plamo-translate-cli), distributed under the PLaMo Community License. No model output is reproduced here.

The norms of the `skill` document type rest on Anthropic's [Skill authoring best practices](https://platform.claude.com/docs/en/agents-and-tools/agent-skills/best-practices). No wording is quoted; only the criteria were adopted: conciseness, no time-sensitive information, and explicit steps.

### The textlint presets that can run alongside

The presets listed under "Relationship to existing open-source tools" in [Design](design.md) were surveyed, not adopted. This repository ships no `.textlintrc`, and the CLI never starts textlint. The one external process it starts is git, when `review` reads the base revision for highlighting changes.

### What this repository distributes

`packages/textlint-rule-preset-tech-maintainability` is this repository's own work. Its only dependency is `kuromojin`.
