---
title: "ライセンス"
doctype: "notice"
---

# ライセンスと第三者の素材

この頁は、suikou の配布条件と、本リポジトリに含まれる第三者の素材を示す。同じ内容をリポジトリ直下の `NOTICE.md` にも置いている。

## ライセンス

suikou 本体は MIT と Apache-2.0 の二重ライセンスで配布する。`LICENSE-MIT` と `LICENSE-APACHE` にある。この文書は、本リポジトリに含まれる第三者の素材と、その扱いを示す。

## 第三者の素材

### テストの素材

`crates/suikou-cli/tests/fixtures/zensical/site/` の HTML は、Zensical 0.1.4 が `content/` の Markdown から生成した出力である。`suikou review` が実際の生成器の出力を扱えることを確かめるために置いている。

この HTML には次の素材が含まれる。

- Zensical のテンプレートが出力する markup。[Zensical](https://zensical.org/) は MIT License であり、Copyright (c) 2025-2026 Zensical and contributors が保持する。
- Lucide のアイコン。SVG として本文へ展開されている。[Lucide](https://lucide.dev/license) は ISC License であり、Copyright (c) 2026 Lucide Icons and Contributors が保持する。素材に含まれる `search` は Feather 由来の一覧にあり、MIT License、Copyright (c) 2013-present Cole Bemis も併せて適用される。

どちらも商用利用の制限を置いていない。条件は、著作権の表示と許諾の表示を複製へ含めることだけである。そのため許諾の本文を `crates/suikou-cli/tests/fixtures/zensical/NOTICE.md` へ写している。

様式と script のファイルは素材へ含めていない。

### 日時の換算

`crates/suikou-cli/src/review/store.rs` の `civil_from_days` は、Howard Hinnant が公開した暦の換算のアルゴリズムに基づく。出典は <https://howardhinnant.github.io/date_algorithms.html> であり、同ページは自由に使用できるものとして公開している。

## 含まれないもの

### 参照コーパス

`corpus/baselines.toml` の実測値は、次のリポジトリの文書を計測して得た。文書そのものは本リポジトリへ含めない。`corpus/fetch.sh` が取得し、`corpus/cache/` へ展開する。同ディレクトリは `.gitignore` の対象である。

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

計測して得た統計量だけを `corpus/baselines.toml` へ記録する。本文の引用は収録しない。各リポジトリのライセンスは取得元で確認する。

### 参考にした規範

`glossary/` の語彙選定の方針は [yomiyasu](https://github.com/nanaism/yomiyasu)（MIT License、Copyright (c) 2026 nanaism）の規範を参考にした。表現は引用せず、判断基準の考え方のみを取り入れて独自に作成している。経緯は `glossary/README.md` にある。

`research/translationese/` は [coji/natural-japanese](https://github.com/coji/natural-japanese)（MIT License、Copyright (c) 2026 coji）の各規則を、本リポジトリの基準で計測した記録である。規則の実装は取り込んでいない。

訳語の検証には [PLaMo Translate](https://github.com/pfnet/plamo-translate-cli) を用いた。PLaMo Community License のもとで配布されている。モデルの出力そのものは収録していない。

`skill` のドキュメントタイプの規範は、Anthropic の [Skill authoring best practices](https://platform.claude.com/docs/en/agents-and-tools/agent-skills/best-practices) を根拠にしている。表現は引用せず、簡潔さ、時点に依存しない記述、手順の明示という判断基準だけを採用した。

### 併用できる textlint のプリセット

`docs/content/*/design.md` の「他の OSS との関係」が挙げるプリセットは、調査の対象であり、本リポジトリは搭載していない。`.textlintrc` を置いておらず、CLI は textlint を起動しない。外部のプロセスを起動するのは、`review` が変更の基準を git から取る場合だけである。

### 本リポジトリが配布するもの

`packages/textlint-rule-preset-tech-maintainability` は本リポジトリの成果物である。依存は `kuromojin` のみである。
