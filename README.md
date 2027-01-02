# suikou

suikou は、AI が書いた技術文書の「AI らしさ」を検出して、修正の方針まで示すツールです。日本語と英語の文書に対応しており、執筆前の指針と執筆後の検査を1つの流れとして扱います。

[English](README.en.md) · [ドキュメント](https://kazuyoshiakiyama.github.io/suikou/ja/)

[![CI](https://github.com/KazuyoshiAkiyama/suikou/actions/workflows/ci.yml/badge.svg)](https://github.com/KazuyoshiAkiyama/suikou/actions/workflows/ci.yml)
[![Pages](https://github.com/KazuyoshiAkiyama/suikou/actions/workflows/pages.yml/badge.svg)](https://github.com/KazuyoshiAkiyama/suikou/actions/workflows/pages.yml)
[![Release](https://img.shields.io/github/v/release/KazuyoshiAkiyama/suikou)](https://github.com/KazuyoshiAkiyama/suikou/releases)
[![Docs](https://img.shields.io/badge/docs-GitHub%20Pages-blue)](https://kazuyoshiakiyama.github.io/suikou/)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#ライセンス)

## Before/After

**Before**（指摘 36件）

````markdown
## 5. ログファイルの切り替え方式

切り替えの方式は2つある。アプリケーションがログファイルを開き直せるかどうかで選ぶ。

### 5.1 名前の変更と SIGHUP(既定)

1. ログファイルの名前を変える。
2. アプリケーションへ SIGHUP を送る。
3. アプリケーションがファイルを開き直し、新しいファイルへ書き始める。

名前を変えるだけなので、書かれた行は失われない。名前を変えた後も、アプリケーションは開き直すまで、元のファイルの記述子へ書き続ける。その行は名前を変えた世代に残る。

この方式は、アプリケーションが SIGHUP を受けてファイルを開き直せることを前提にする。
````

**After**（指摘 0件）

````markdown
## ログファイルのローテーション方式

方式は、名前の変更と SIGHUP を使うものと、複製してから空にするものがある。アプリケーションがログファイルを再オープンできるかどうかで選ぶ。

### 名前の変更と SIGHUP(既定)

1. ログファイルをリネームする。
2. アプリケーションへ SIGHUP を送る。
3. アプリケーションがファイルを再オープンし、作成されたファイルへ書き始める。

リネームするだけなので、書かれた行は失われない。リネームした後も、アプリケーションは再オープンするまで、元のファイルの記述子へ書き続ける。その行はリネームした世代に残る。

この方式は、アプリケーションが SIGHUP を受けてファイルを再オープンできることを前提にする。
````

Before は、スキルも文脈も持たない Claude Sonnet が書いた設計文書の一節です。After は、suikou のスキルだけを入れた別のセッションが、同じ文書を修正した結果です。全文と指示は [`examples/before-after/`](examples/before-after/) にあります。

## クイックスタート

Claude Code では、プラグインとして導入します。次のコマンド1つで、`suikou` コマンド、スキル、hook、MCP サーバーがすべて入ります。

```sh
claude plugin install suikou --marketplace KazuyoshiAkiyama/suikou
```

導入した後は、Claude Code へ「この文書を suikou で検査して修正して」と依頼するだけです。

Claude Code 以外の環境では、次のスクリプトで `suikou` コマンドを導入します。日本語の辞書を同梱した単一のバイナリであるため、実行に Node.js も Python も必要としません。

```sh
curl -fsSL https://raw.githubusercontent.com/KazuyoshiAkiyama/suikou/main/install.sh | sh
suikou check README.md
```

導入済みの `suikou` は、次のコマンドで最新のリリースへ更新できます。

```sh
suikou update
```

メッセージの言語はロケールに従い、ロケールが日本語の場合は日本語、それ以外の場合は英語で表示されます。`SUIKOU_LANG=ja` を指定すると、日本語が選択されます。

Windows での導入、バージョンの指定、取得元の検証、ソースからのビルドは、[インストールのドキュメント](https://kazuyoshiakiyama.github.io/suikou/ja/install/)を参照してください。

## AI らしさの正体

AI が書いた文章を読んで「どこか AI らしい」と感じても、その理由を説明することは簡単ではありません。suikou の開発は、この感覚を数値で説明する作業から始まりました。

最初に分かったことは、直感が当てにならないという事実です。「AI は同じ文末を繰り返す」「AI は『することができる』と回りくどく書く」といった仮説を立てて計測すると、その多くは成立しませんでした。同じ原文を人間と AI が翻訳した文書で比べると、同じ形の文末が3回続く箇所は区別できません。「することができる」は、人間の訳の方が AI の訳の 2.9 倍多く使っていました。

一方で、計測によって初めて見つかった違いもあります。人間が書いた日本語の技術文書では、文と文の関係を示す単語のうち「たとえば」のような例示が 8.5% から 19.6% を占めます。これに対して、AI が書いた文書では 0.0% でした。AI は結論を並べますが、結論へ至る筋道と具体例を省略します。読者が受ける「説明されていない」という印象は、ここから生じます。

以上の2つの比較の値は、次の表のとおりです。

| 計測した量 | 人間 | AI |
|---|---|---|
| 同じ形の文末が3回続く箇所の比率（同じ原文の翻訳） | 11.8% | 10.5% |
| 関係を示す単語のうち例示が占める比率（日本語の技術文書） | 8.5% から 19.6% | 0.0% |

そのため suikou は、人間と AI の文書の計測値か、明文化されたスタイルガイドを根拠に持つルールだけを採用しています。採用しなかった指標も、棄却した理由とともに[決定の記録](https://kazuyoshiakiyama.github.io/suikou/ja/decisions/)に残しています。

## 特徴

- **計測に基づくルールだけを持ちます。** すべてのルールは、人間と AI の文書の計測値か、明文化されたスタイルガイドを根拠にしています。
- **1回の検査と1回の修正で終わります。** `check` は、位置を持つ指摘と、文書全体から導いた書き直しの方針を同じ出力で返します。
- **書く前に構成と指針を渡します。** `plot` がドキュメントタイプごとの構成を、`brief` が執筆前に読む指針を出力します。これにより初稿の段階で構造が整うため、検査は微修正だけを担います。
- **ブラウザーでレビューできます。** `review` がビルド済みの文書サイトを配信して、読者が置いたコメントを原文のファイル、行、列とともに記録します。
- **文のつながりを検査します。** 単語の選び方に加えて、主題が前の文と接続しているか、連用中止に偏っていないかを検査します。
- **高速に動作します。** 9件の日本語の文書を 0.1 秒以内に検査します。そのため、保存のたびに実行しても作業を妨げません。

## 使い方

文書を書くときは、構成を決めてから本文を書いて、最後に1回だけ検査します。

```sh
suikou doctype                               # ドキュメントタイプを選ぶ
suikou plot docs/guide.md --doctype howto    # 書く前に構成を決める
suikou brief --doctype howto --lang ja       # 書く前に指針を読む
suikou check docs/guide.md                   # 書いたものを検査する
```

`brief` の出力は、そのまま AI へ渡す指示として使えます。出力には、読者が各節で知りたいことと、人間の文書でよく使われる文と見出しの例が含まれます。

執筆の流れと規範は[書き方のドキュメント](https://kazuyoshiakiyama.github.io/suikou/ja/writing/)に、閾値を自分の文書に合わせる手順は[調整のドキュメント](https://kazuyoshiakiyama.github.io/suikou/ja/tuning/)にあります。

## レビュー

`review` は、ビルド済みの文書サイトをそのまま配信します。読者はその画面をブラウザーで読みながら、単語、文、段落へコメントを置きます。

![suikou review の画面。変更した単語が赤字になり、カーソルを当てると変更前の文字列が出る。右下にコメントの一覧がある](docs/images/review.png)

```sh
suikou review docs/site --content docs/content   # 配信する
suikou review --list --content docs/content      # 記録を ファイル:行:列 の形で出力する
```

- コミットしていない変更が赤字になり、カーソルを当てると変更前の文字列が表示されます。
- コメントは `.suikou/review/` に記録されます。原文は書き換えません。
- README や `SKILL.md` のように文書サイトへ載せない文書も、同じ画面に並べられます。
- ビルド済みの HTML へ script を差し込む方式であり、生成器を問いません。

位置の解決の仕組みと、文書サイトへ載せない文書を並べる手順は、[設計のドキュメント](https://kazuyoshiakiyama.github.io/suikou/ja/design/)を参照してください。

## エージェントとの連携

Claude Code のプラグインは、次のものを追加します。

| 追加するもの | 内容 |
|---|---|
| `suikou` コマンド | 最初の実行のときに、環境に合う配布物を取得する |
| `suikou` スキル | 技術文書を書き、検査する手順 |
| `ja-style` スキル | 日本語の技術文書の文体の規約 |
| `en-style` スキル | 英語の技術文書の文体の規約 |
| `figures` スキル | 技術文書へ図を入れるときの規約 |
| `damnatio-memoriae` スキル | 古い指示や残骸を、言及と削除指示の残骸まで含めて消す手順 |
| `damnatio-memoriae-full` スキル | git履歴まで書き換えて対象を消す手順（明示指示時のみ） |
| `suikou-writer` エージェント | 会話の文脈を持たない状態で文書を執筆して、検査まで行う |
| hook | 文書を書いた直後に、段落の意図の確認を促す |
| MCP サーバー | `check` と `brief` をツールとして提供する |

`suikou-writer` は、`@agent-suikou:suikou-writer` と入力するか、「suikou-writer で README を書いて」と依頼して使用します。

Claude Code 以外のエージェントへは、スキルだけを追加できます。`suikou` コマンドは、先に `install.sh` で導入します。

```sh
npx skills add KazuyoshiAkiyama/suikou
```

それぞれの層の分担は[設計のドキュメント](https://kazuyoshiakiyama.github.io/suikou/ja/design/)にあります。

## ドキュメント

ドキュメントは <https://kazuyoshiakiyama.github.io/suikou/> で公開しています。

| ドキュメント | 内容 |
|---|---|
| [インストール](https://kazuyoshiakiyama.github.io/suikou/ja/install/) | 導入の手順、取得元の検証、ソースからのビルド |
| [書き方](https://kazuyoshiakiyama.github.io/suikou/ja/writing/) | 執筆の流れ、文の組み立て方、用語の選定基準 |
| [調整](https://kazuyoshiakiyama.github.io/suikou/ja/tuning/) | 閾値を自分の文書の計測から決め直す手順 |
| [設計](https://kazuyoshiakiyama.github.io/suikou/ja/design/) | 設計の全体像、計測値とその根拠 |
| [指標](https://kazuyoshiakiyama.github.io/suikou/ja/metrics/) | 各指標と規則の厳密な定義 |
| [開発](https://kazuyoshiakiyama.github.io/suikou/ja/development/) | ビルドの手順と、維持すべき不変条件 |
| [決定の記録](https://kazuyoshiakiyama.github.io/suikou/ja/decisions/) | 設計判断の経緯 |

## ライセンス

本プロジェクトは MIT または Apache-2.0 のいずれかのライセンスを選択して利用できます。第三者の素材とその扱いは [NOTICE.md](NOTICE.md) にまとめています。
