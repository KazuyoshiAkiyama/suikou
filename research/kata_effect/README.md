# カタカナ語の指示の効果の計測

`brief` へ足したカタカナ語の指示が初稿の語の選択を変えるかを測る。経緯は D-54 と T30 にある。

## 条件

仕様15件の題と含める事実を固定し、指示だけを変える。仕様は `specs/` にある。
どの仕様にも対象の10語（漢語とカタカナ語の両側）を書いていない。書くと書き手を誘導する。

条件 A と条件 B の違いは `brief` の2行だけである。

```sh
for dt in howto reference design; do
  suikou brief --doctype $dt --lang ja --detail balanced > brief_b_$dt.md
  grep -v "カタカナ語を選ぶ\|一覧→リスト" brief_b_$dt.md > brief_a_$dt.md
done
```

書き手には、渡した指針だけに従うこと、仕様の事実をすべて含めること、書き出したら
読み返して直さないこと、検査を実行しないことを指示する。3つの書き手に5件ずつ割り当て、
条件ごとに15件を得る。書き手が自分の出力を推敲すると、測る対象が初稿でなくなる。

## 計測

```sh
python3 count.py <条件Aのディレクトリ> <条件Bのディレクトリ>
cargo run --release --features lindera-unidic --example draft_findings -- <ディレクトリ> ja
```

`count.py` は対の両側の出現数を数える。コードブロックとインラインコードを除く。
`パス` は `パスワード` の一部としても現れるため、正味の件数は差し引いて読む。
