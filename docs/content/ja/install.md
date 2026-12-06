---
title: "インストール"
doctype: "howto"
---

suikou のインストールは、導入用のスクリプトを実行する方法をデフォルトとする。このページでは、スクリプトによる導入のほかに、取得元の検証、アーカイブからの手動での導入、ソースからのビルドを扱う。

## 前提

対応する環境は、Linux（x86_64）、macOS（Apple シリコン）、Windows（x86_64）である。スクリプトによる導入には `curl` と `sh` を使う。配布物には日本語の辞書が同梱されているため、導入した後はネットワーク接続を必要としない。

## 手順

### スクリプトで導入する

次のスクリプトは、実行した環境に合う配布物を選び、チェックサムを照合したうえで `~/.local/bin` へ配置する。チェックサムが `SHA256SUMS` と一致しない場合は、何も導入しない。

```sh
curl -fsSL https://raw.githubusercontent.com/KazuyoshiAkiyama/suikou/main/install.sh | sh
```

バージョンや導入先を変更する場合は、引数を渡す。

```sh
curl -fsSL https://raw.githubusercontent.com/KazuyoshiAkiyama/suikou/main/install.sh \
  | sh -s -- --version v0.7.1 --dir ~/bin
```

パイプで直接渡すと、取得した内容をそのまま実行することになる。スクリプトの内容を読んでから実行する場合は、いったん保存する。

```sh
curl -fsSL -o install.sh https://raw.githubusercontent.com/KazuyoshiAkiyama/suikou/main/install.sh
less install.sh
sh install.sh
```

### Claude Code のプラグインとして導入する

Claude Code では、プラグインとして導入する。次のコマンドは、`suikou` コマンド、スキル、`suikou-writer` エージェント、hook、MCP サーバーを追加する。`suikou-writer` エージェントは、エージェントの定義を変更しない限り、Sonnet のモデルで動作する。Claude Code のセッションの中では、同じ引数で `/plugin install` を実行する。

```sh
claude plugin install suikou --marketplace KazuyoshiAkiyama/suikou
```

プラグインの `suikou` コマンドは、最初の実行のときに `install.sh` を実行して、配布物を `~/.local/bin` へ配置する。そのため、プラグインを使う場合は、スクリプトによる導入を別に行う必要は無い。この仕組みは Linux と macOS で動作する。

### プラグインを使わずにスキルと hook を配置する

プラグインを使わない場合は、`suikou setup` でスキルと hook を配置できる。このコマンドは、Claude Code のスキルを `~/.claude/skills/` へ、`suikou-writer` エージェントを `~/.claude/agents/` へ配置して、hook を `~/.claude/settings.json` へ登録する。`settings.json` にある設定は残り、登録済みの hook は重複して登録されない。`settings.json` を JSON として読めない場合は、何も書き換えずに終了する。プラグインと併用すると hook が2回動作するため、どちらか一方だけを使う。

```sh
suikou setup             # ~/.claude へ配置する
suikou setup --project   # 作業ディレクトリの .claude へ配置する
```

Claude Code 以外のエージェントへは、`npx skills add KazuyoshiAkiyama/suikou` でスキルを追加できる。

### 配布物の取得元を検証する

配布物がこのリポジトリのワークフローでビルドされたものであることは、GitHub のビルドの証明で検証できる。

```sh
gh attestation verify suikou-v0.7.1-x86_64-unknown-linux-gnu.tar.xz --repo KazuyoshiAkiyama/suikou
```

### アーカイブから手動で導入する

スクリプトを使わない場合は、[GitHub Releases](https://github.com/KazuyoshiAkiyama/suikou/releases) からアーカイブを取得して配置する。

```sh
tar xf suikou-v<バージョン>-<ターゲット>.tar.xz
cd suikou-v<バージョン>-<ターゲット>
install -m 755 suikou ~/.local/bin/
```

Linux では glibc 版と musl 版を配布している。環境に応じて、次のように選択する。

- glibc がある環境では、glibc 版を選択する。musl のメモリ割り当ては速度の面で不利になるためである。
- Alpine のように glibc が無い環境では、musl 版を選択する。

スクリプトで導入する場合は、この選択が自動で行われる。

Windows では zip アーカイブを展開し、`suikou.exe` を PATH に含まれるディレクトリへ配置する。

### ソースからビルドする

ソースから導入する場合は、辞書を含める feature を指定する。

```sh
cargo install --git https://github.com/KazuyoshiAkiyama/suikou suikou-cli --features lindera-unidic
```

この feature を省略すると、辞書を含まない構成になり、英語だけが対象になる。その構成で日本語の文書を検査すると、suikou は異常終了する。辞書が無いまま空の解析結果を返すと、漢語率も連用中止も 0 として算出され、「指摘なし」という誤った判定になるためである。

### 更新する

導入済みの `suikou` は、`suikou update` で更新する。このコマンドは、リリースのバージョン番号が導入済みのバイナリより高い場合に、実行中の `suikou` のバイナリを最新のリリースのバイナリへ置換する。配置先は、実行中の `suikou` があるディレクトリ（例えば `~/.local/bin`）である。導入済みのバイナリがすでに最新のリリースである場合は、`suikou: 最新である（導入済み 0.7.0、リリース v0.6.0）` の形式のメッセージを表示して、何も変更しない。メッセージの中のバージョン番号は、環境によって異なる。

```sh
suikou update                    # 最新のリリースへ更新する
suikou update --version v0.6.0   # 指定したリリースを導入する
```

`--version` にタグを指定すると、バージョン番号が導入済みのバイナリより高い場合も低い場合も、そのリリースを導入する。古いリリースへ戻す場合は、この引数を使用する。

`suikou update` は、最初の導入で使用するものと同じ `install.sh` を実行する。このスクリプトはバイナリに同梱されている。そのため、アーカイブはリリースの `SHA256SUMS` と照合され、置換後に `selftest` が実行される。照合に失敗した場合は、何も置換しない。実行に必要なものもスクリプトによる導入と同じであり、`sh`、`curl` または `wget`、`tar`、ネットワーク接続である。

`install.sh` には、リリースのバージョン番号が `<version>` より高い場合に限り導入する `--only-newer-than <version>` という引数があり、`suikou update` はこの引数を使用する。利用者がこの引数を指定する必要は、通常は無い。

`suikou setup` でホームディレクトリの `.claude` へスキルを配置していた場合は、`suikou update` がバイナリの置換後に、導入したバイナリで `suikou setup` を実行する。これにより、スキル、`suikou-writer` エージェント、hook がバイナリに追従する。一方、`suikou setup --project` でプロジェクトへ配置したスキルは更新されない。その場合は、更新後にそのプロジェクトで `suikou setup --project` を実行する。Claude Code のプラグインを使用している場合は、スキルはプラグイン自体が配布する。プラグインが最初の実行のときに導入した `suikou` コマンドは、`suikou update` で更新する。

Windows では `suikou update` を利用できず、このコマンドはエラーで終了する。Windows で更新する場合は、GitHub Releases から取得した zip アーカイブを展開して、`suikou.exe` を置換する。

## 確認

導入した後に `selftest` を実行する。

```sh
suikou selftest
```

このコマンドは、辞書を実際に読み込んで解析を実行する。辞書を含まないバイナリは、ここで異常終了する。バージョンの表示だけでは辞書の有無を判定できないため、実際の解析で確認する方式にしている。

## メッセージの言語

`suikou` は、ロケールに従って、メッセージを日本語または英語で表示する。メッセージの言語は、環境変数 `SUIKOU_LANG`、`LC_ALL`、`LC_MESSAGES`、`LANG` をこの順に参照して、空でない最初の値で決定する。その値の言語コードが `ja` である場合（例えば `ja` や `ja_JP.UTF-8`）は、メッセージは日本語になる。それ以外の値である場合と、どの環境変数も設定されていない場合は、メッセージは英語になる。

`SUIKOU_LANG` は、システムのロケールを変更せずにメッセージの言語を選択するための環境変数である。

```sh
SUIKOU_LANG=ja suikou check README.md
SUIKOU_LANG=en suikou check README.md
```

ロケールに従うものは、エラーメッセージと結果のメッセージ、`--help` と `--version` の表示、`install.sh` のメッセージである。`check` のレポートでは、見出し、ルールの説明、文書の指標に対するガイダンスがロケールに従う。JSON 形式の出力（`--format json`）は、Markdown 形式の出力と同じメッセージを、同じ言語で含む。

メッセージの言語は、検査する文書の言語から独立している。例えば、日本語の文書を英語のロケールで検査すると、次のように英語のレポートが出力される。そのため、日本語を流暢に読めない利用者も、`suikou` を使用して日本語の文書を作成できる。

```
## Places to fix

### A word depends on the time of writing. The document goes out of date — maint/time-dependent (1)

- L48:29 直近｜…Me 上のカラムナストアで、直近 7 日分を保持する()。
```

一方、`brief`、`plot`、`doctype`、hook が出力するテキストは、ロケールに従わない。このテキストは作成する文書の言語に合わせるものであり、`--lang` で選択する。レポートの中でも、位置に付く注記（例えば `3文`）と、不足している節に対するガイダンスは、日本語のままである。プロジェクトが `.suikou/profile.toml` で上書きしたガイダンスは、記述されたとおりに出力される。
