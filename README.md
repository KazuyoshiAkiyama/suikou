# suikou

suikou は、日本語と英語の技術文書を対象とする lint ツール兼執筆ハーネスである。生成 AI が書いた技術文書に現れる傾向を検出し、執筆前の指針、執筆後の検査、人によるレビューまでを1つの流れとして扱う。

[English](README.en.md) · [ドキュメント](https://kazuyoshiakiyama.github.io/suikou/ja/)

[![CI](https://github.com/KazuyoshiAkiyama/suikou/actions/workflows/ci.yml/badge.svg)](https://github.com/KazuyoshiAkiyama/suikou/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/KazuyoshiAkiyama/suikou)](https://github.com/KazuyoshiAkiyama/suikou/releases)
[![Docs](https://img.shields.io/badge/docs-GitHub%20Pages-blue)](https://kazuyoshiakiyama.github.io/suikou/)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#ライセンス)

![suikou review の画面。変更した単語が赤字になり、カーソルを当てると変更前の文字列が出る。右下にコメントの一覧がある](docs/images/review.png)

## 特徴

- **実測に基づく規則だけを持つ。** すべての規則は、人間と AI の文書の計測値か、明文化されたスタイルガイドを根拠にしている。採用しなかった指標も、その理由とともに記録している。
- **1回の検査と1回の修正で終わる。** `check` は、位置を持つ指摘と、文書全体から導いた書き直しの方針を同じ出力で返す。
- **書く前に構成と指針を渡す。** `plot` がドキュメントタイプごとの構成を、`brief` が執筆前に読む指針を出力する。これにより初稿の段階で構造が整うため、検査は微修正だけを担う。
- **ブラウザーでレビューできる。** `review` がビルド済みの文書サイトを配信し、読者が置いたコメントを原文のファイル、行、列とともに記録する。変更した箇所は単語の単位で赤字になる。
- **文のつながりを検査する。** 単語の選び方に加えて、主題が前の文と接続しているか、連用中止に偏っていないかを検査する。
- **単一のバイナリで動く。** 日本語の辞書を同梱しており、Node.js も Python も必要としない。MCP サーバーとしても起動できる。

## インストール

```sh
curl -fsSL https://raw.githubusercontent.com/KazuyoshiAkiyama/suikou/main/install.sh | sh
```

このスクリプトは、環境に合う配布物を選び、チェックサムを照合したうえで `~/.local/bin` へ配置する。Linux、macOS、Windows に対応している。

バージョンの指定、取得元の検証、手動での導入、ソースからのビルドは、[インストールのドキュメント](https://kazuyoshiakiyama.github.io/suikou/ja/install/)を参照する。

## 使い方

文書を書くときは、構成を決めてから本文を書き、最後に1回だけ検査する。

```sh
suikou doctype                               # ドキュメントタイプを選ぶ
suikou plot docs/guide.md --doctype howto    # 書く前に構成を決める
suikou brief --doctype howto --lang ja       # 書く前に指針を読む
suikou check docs/guide.md                   # 書いたものを検査する
```

`check` を実行すると、その出力として書き直しの方針と、直す箇所の一覧が返る。

```text
## 書き直しの方針

- 段落間の接続に指示詞を使い、名詞の再掲を減らす

## 直す箇所

### 箇条書きの導入文が項目と結びついている — maint/list-lead-in（1件）

- L12:1 「以下の目的で使います:」
```

執筆の流れと規範は[書き方のドキュメント](https://kazuyoshiakiyama.github.io/suikou/ja/writing/)に、閾値を自分の文書に合わせる手順は[調整のドキュメント](https://kazuyoshiakiyama.github.io/suikou/ja/tuning/)にある。

## レビュー

`review` は、ビルド済みの文書サイトをそのまま配信する。読者はその画面をブラウザーで読みながら、単語、文、段落へコメントを置く。

```sh
suikou review docs/site --content docs/content   # 配信する
suikou review --list --content docs/content      # 記録を ファイル:行:列 の形で出力する
```

- コミットしていない変更が赤字になり、カーソルを当てると変更前の文字列が表示される。
- コメントは `.suikou/review/` に記録される。原文は書き換えない。
- README や `SKILL.md` のように文書サイトへ載せない文書も、同じ画面に並べられる。
- ビルド済みの HTML へ script を差し込む方式であり、生成器を問わない。

位置の解決の仕組みと、文書サイトへ載せない文書を並べる手順は、[設計のドキュメント](https://kazuyoshiakiyama.github.io/suikou/ja/design/)を参照する。

## エージェントとの連携

Claude Code では、スキルと hooks を組み合わせて使う。`skills/` にあるスキルが執筆とレビューの手順を示し、hooks が書いた直後に段落の意図の確認を促す。

```sh
suikou hook config   # .claude/settings.json へ登録する JSON を出力する
suikou mcp           # MCP サーバーとして起動する
```

この MCP サーバーは `check` と `brief` をツールとして提供する。それぞれの層の分担は[設計のドキュメント](https://kazuyoshiakiyama.github.io/suikou/ja/design/)にある。

## ドキュメント

ドキュメントは <https://kazuyoshiakiyama.github.io/suikou/> で公開している。

| ドキュメント | 内容 |
|---|---|
| [インストール](https://kazuyoshiakiyama.github.io/suikou/ja/install/) | 導入の手順、取得元の検証、ソースからのビルド |
| [書き方](https://kazuyoshiakiyama.github.io/suikou/ja/writing/) | 執筆の流れ、文の組み立て方、用語の選定基準 |
| [調整](https://kazuyoshiakiyama.github.io/suikou/ja/tuning/) | 閾値を自分の文書の実測から決め直す手順 |
| [設計](https://kazuyoshiakiyama.github.io/suikou/ja/design/) | 設計の全体像、実測値とその根拠 |
| [指標](https://kazuyoshiakiyama.github.io/suikou/ja/metrics/) | 各指標と規則の厳密な定義 |
| [開発](https://kazuyoshiakiyama.github.io/suikou/ja/development/) | ビルドの手順と、維持すべき不変条件 |
| [決定の記録](https://kazuyoshiakiyama.github.io/suikou/ja/decisions/) | 設計判断の経緯 |

## ライセンス

本プロジェクトは MIT または Apache-2.0 のいずれかのライセンスを選択して利用できる。第三者の素材とその扱いは [NOTICE.md](NOTICE.md) にまとめている。
