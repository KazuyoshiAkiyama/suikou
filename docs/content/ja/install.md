---
title: "インストール"
doctype: "howto"
---

suikou のインストールは、導入用のスクリプトを実行する方法を既定とする。このページでは、スクリプトによる導入のほかに、取得元の検証、アーカイブからの手動での導入、ソースからのビルドを扱う。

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
  | sh -s -- --version v0.5.1 --dir ~/bin
```

パイプで直接渡すと、取得した内容をそのまま実行することになる。スクリプトの内容を読んでから実行する場合は、いったん保存する。

```sh
curl -fsSL -o install.sh https://raw.githubusercontent.com/KazuyoshiAkiyama/suikou/main/install.sh
less install.sh
sh install.sh
```

### 配布物の取得元を検証する

配布物がこのリポジトリのワークフローでビルドされたものであることは、GitHub のビルドの証明で検証できる。

```sh
gh attestation verify suikou-v0.5.1-x86_64-unknown-linux-gnu.tar.xz --repo KazuyoshiAkiyama/suikou
```

### アーカイブから手動で導入する

スクリプトを使わない場合は、[GitHub Releases](https://github.com/KazuyoshiAkiyama/suikou/releases) からアーカイブを取得して配置する。

```sh
tar xf suikou-v<バージョン>-<ターゲット>.tar.xz
cd suikou-v<バージョン>-<ターゲット>
install -m 755 suikou ~/.local/bin/
```

Linux では glibc 版と musl 版を配布している。glibc がある環境では glibc 版を選ぶ。musl のメモリ割り当ては速度の面で不利になるためである。Alpine のように glibc が無い環境では musl 版を選ぶ。スクリプトで導入する場合は、この選択が自動で行われる。

Windows では zip アーカイブを展開し、`suikou.exe` を PATH に含まれるディレクトリへ配置する。

### ソースからビルドする

ソースから導入する場合は、辞書を含める feature を指定する。

```sh
cargo install --git https://github.com/KazuyoshiAkiyama/suikou suikou-cli --features lindera-unidic
```

この feature を省略すると、辞書を含まない構成になり、英語だけが対象になる。その構成で日本語の文書を検査すると、suikou は異常終了する。辞書が無いまま空の解析結果を返すと、漢語率も連用中止も 0 として算出され、「指摘なし」という誤った判定になるためである。

## 確認

導入した後に `selftest` を実行する。

```sh
suikou selftest
```

このコマンドは、辞書を実際に読み込んで解析を実行する。辞書を含まないバイナリは、ここで異常終了する。バージョンの表示だけでは辞書の有無を判定できないため、実際の解析で確認する方式にしている。
