---
title: "ライセンス"
doctype: "notice"
---

# ライセンスと第三者の素材

この頁は、suikou の配布条件と、本リポジトリに含まれる第三者の素材を示す。同じ内容をリポジトリ直下の `NOTICE.md` にも置いている。

## ライセンス

suikou 本体は MIT と Apache-2.0 の二重ライセンスで配布する。その本文は `LICENSE-MIT` と `LICENSE-APACHE` にある。

## 第三者の素材

### テストの素材

`crates/suikou-cli/tests/fixtures/zensical/site/` の HTML は、Zensical 0.1.4 が `content/` の Markdown から生成した出力である。`suikou review` が実際の生成器の出力を扱えることを確かめるために置いている。

この HTML には次の素材が含まれる。

- Zensical のテンプレートが出力する markup。[Zensical](https://zensical.org/) は MIT License であり、Copyright (c) 2025-2026 Zensical and contributors が保持する。
- Lucide のアイコン。SVG として本文へ展開されている。[Lucide](https://lucide.dev/license) は ISC License であり、Copyright (c) 2026 Lucide Icons and Contributors が保持する。素材に含まれる `search` は Feather 由来の一覧にあり、MIT License、Copyright (c) 2013-present Cole Bemis も併せて適用される。

どちらも商用利用の制限を置いていない。その条件は、著作権の表示と許諾の表示を複製へ含めることだけである。そのため許諾の本文を `crates/suikou-cli/tests/fixtures/zensical/NOTICE.md` へ写している。

様式と script のファイルは素材へ含めていない。

### 日時の換算

`crates/suikou-cli/src/review/store.rs` の `civil_from_days` は、Howard Hinnant が公開した暦の換算のアルゴリズムに基づく。出典は <https://howardhinnant.github.io/date_algorithms.html> であり、同ページは自由に使用できるものとして公開している。

## 含まれないもの

### 参照コーパス

`corpus/baselines.toml` の計測値は、次のリポジトリの文書を計測して得た。これらの文書そのものは本リポジトリへ含めない。`corpus/fetch.sh` が取得し、`corpus/cache/` へ展開する。同ディレクトリは `.gitignore` の対象である。

| 取得元 | 用途 |
|---|---|
| torvalds/linux（Documentation） | 英語の参照 |
| rust-lang/book | 英語と日本語訳の参照 |
| django/django | 英語の参照 |
| google/eng-practices | 英語の参照 |
| awsdocs/amazon-s3-userguide | 英語の参照 |
| awsdocs/aws-cloudformation-user-guide | 英語の参照 |
| kubernetes/website | 日本語訳の参照 |
| vuejs-translations/docs-ja | 日本語訳の参照 |
| kaityo256/sevendayshpc | 日本語のネイティブ執筆の参照 |
| kaityo256/python_zero | 日本語のネイティブ執筆の参照 |
| future-architect/coding-standards | 日本語のネイティブ執筆の参照 |
| kaityo256/github | 日本語のネイティブ執筆の参照 |
| asciidwango/js-primer | 日本語のネイティブ執筆の参照 |
| azu/JavaScript-Plugin-Architecture、azu/promises-book | 日本語のネイティブ執筆の参照 |
| dwango/scala_text | 日本語のネイティブ執筆の参照 |
| hatena/Hatena-Textbook | 日本語のネイティブ執筆の参照 |
| mixi-inc/iOSTraining、mixi-inc/AndroidTraining、mixi-inc/JavaScriptTraining | 日本語のネイティブ執筆の参照 |
| cookpad/styleguide | 日本語のネイティブ執筆の参照 |

計測して得た統計量だけを `corpus/baselines.toml` へ記録しており、本文の引用は収録していない。ほかの記録は次のとおりである。

- `corpus/phrases/ja.toml` には、5人以上の所有者に共通する、7個以下の形態素からなる定型表現だけを記録している。
- `corpus/phrases/en.toml` には、同じ条件で、文頭の4単語以下の表現だけを記録している。
- `corpus/frames/ja.toml` と `corpus/frames/en.toml` には、具体的な語句を記号に置き換えた文の型だけを記録している。
- `corpus/headings/` には、見出しとタイトルの形だけを記録している。

これらのリポジトリのライセンスは取得元で確認する。

日本語のネイティブ執筆の参照は、`research/corpus/fetch_native_ja.py` が 2022-11-30 より前のコミットの時点で取得する。設計文書、手順書、概要の文書は、`research/corpus/fetch_pre_llm_ja.py` が GitHub のコード検索で候補を探し、同じ基準日より前のコミットの内容を取得する。

団体が PDF で公開する仕様書と指針は、`research/corpus/fetch_spec_pdf_ja.py` が取得する。取得元は、エコーネットコンソーシアム、デジタル庁、情報処理推進機構（IPA）、SESSAME の公開ページであり、2022-11-30 より前に作成された PDF に限る。

所有者を起点にした文書は `research/corpus/fetch_snowball_ja.py` が、Qiita の記事は `research/corpus/fetch_qiita_ja.py` が、Zenn の記事は `research/corpus/fetch_zenn_ja.py` が取得する。日本語の決定の記録と設計文書は `research/corpus/fetch_typed_ja.py` がリポジトリの検索から探す。Qiita の記事は検索 API から取得し、最終更新が 2022-11-30 より前のものに限る。AI が書いた日本語と英語の記事は `research/corpus/fetch_ai_columns_ja.py` と `research/corpus/fetch_ai_columns_en.py` が、英語のブログの記事は `research/corpus/fetch_blog_en.py` が取得する。

この方法で取得した文書の取得元は、取得のたびに `corpus/cache/` の `provenance.tsv` へ記録され、本リポジトリには含まれない。

### 参考にした規範

`glossary/` の語彙選定の方針は [yomiyasu](https://github.com/nanaism/yomiyasu)（MIT License、Copyright (c) 2026 nanaism）の規範を参考にした。その表現は引用せず、判断基準の考え方のみを取り入れて独自に作成している。経緯は `glossary/README.md` にある。

`research/translationese/` は [coji/natural-japanese](https://github.com/coji/natural-japanese)（MIT License、Copyright (c) 2026 coji）の各規則を、本リポジトリの基準で計測した記録である。その規則の実装は取り込んでいない。

訳語の検証には [PLaMo Translate](https://github.com/pfnet/plamo-translate-cli) を用いた。PLaMo Community License のもとで配布されている。このモデルの出力そのものは収録していない。

`skill` のドキュメントタイプの規範は、Anthropic の [Skill authoring best practices](https://platform.claude.com/docs/en/agents-and-tools/agent-skills/best-practices) を根拠にしている。表現は引用せず、簡潔さ、時点に依存しない記述、手順の明示という判断基準だけを採用した。

### 併用できる textlint のプリセット

`docs/content/*/design.md` の「他の OSS との関係」が挙げるプリセットは、調査の対象であり、本リポジトリは搭載していない。`.textlintrc` を置いておらず、CLI は textlint を起動しない。外部のプロセスを起動するのは、`review` が変更の基準を git から取る場合だけである。

### 本リポジトリが配布するもの

`packages/textlint-rule-preset-tech-maintainability` は本リポジトリの成果物である。依存は `kuromojin` のみである。
