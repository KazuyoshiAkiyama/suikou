# 生成前の指示の内容 実装計画

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `brief` に2件の行動の指示を追加し、初稿の指摘数を正しく数えるハーネスを用意して、介入の効果を計測できる状態にする。

**Architecture:** `brief.rs` の `render_ja` と `render_en` へ行動の指示を追加する。指標の名前は書かない。計測は `examples/` のハーネスで行い、局所の指摘と文書指標を別に数える。

**Tech Stack:** Rust 2021、lindera 6.0.0 + UniDic（`--features lindera-unidic`）、`clap`、`serde_json`

**Spec:** `docs/superpowers/specs/2026-11-27-generation-time-intervention-design.md`

## Global Constraints

- `brief` の出力に指標の名前を書かない。禁止語は `brief.rs:406` の `forbidden_ja` と `forbidden_en` にある。`連用中止`、`漢語率`、`MATTR`、`変動係数`、`テ形接続`、`renyo`、`coefficient of variation`、`kango`。
- `does_not_mention_vocabulary_or_structure_metrics` を書き換えない。このテストが通ったまま追加する。
- 既定の feature（lindera なし）で `cargo test --all`、`cargo fmt --all`、`cargo clippy --all-targets -- -D warnings` のすべてが通ること。
- 指摘の件数は `--format json` から数える。`grep -c ':[0-9]*:[0-9]*:'` を使わない。文書指標は位置を持たないため常にゼロと数えられる。
- 局所の指摘は `positions` の件数と `truncated` の和を取る。`Report::MAX_POSITIONS_PER_RULE` が20で切るため、和を取らないと飽和する。
- `corpus/baselines.toml` を変更しない。

## Review Focus

- 文書が1段落しかない、または地の文を持たない場合に、ハーネスが値を出せずパニックしないこと。
- `brief --detail concise` に行動の指示を加えないこと。D-10 は構造の規則が concise で守られることを根拠に詳細度を分けている。語彙の指示を concise へ入れると、この区分が崩れる。
- 英語側の出力に日本語の指示が混ざらないこと。`render_en` と `render_ja` は独立している。
- ハーネスが `.suikou/profile.toml` の上書きを読まないこと。閾値は組み込みの `oss` を直接与える。同ファイルは `ja.mattr100` を 0.60 から 0.64 へ緩める。
- 閾値の範囲内に収まった指標の値も記録すること。記録しないと、閾値をまたがない改善が見えない。

---

## ファイル構成

| ファイル | 責務 |
|---|---|
| `crates/suikou-cli/src/brief.rs` | 行動の指示を2件追加する。`balanced` と `detailed` のみ |
| `crates/suikou-core/examples/draft_findings.rs` | 新設。初稿の指摘数と指標の値を数える |
| `docs/content/{ja,en}/writing.md` | 追加した指示を執筆規約に反映する |

---

### Task 1: 初稿の指摘数を数えるハーネス

**Files:**
- Create: `crates/suikou-core/examples/draft_findings.rs`

**Interfaces:**
- Consumes: `suikou_core::check::evaluate(doc, lang, morph, profile) -> Report`、`suikou_core::profile::Profile::builtin("oss")`、`suikou_core::structure::{check_universal, check_lead}`、`suikou_core::report::Severity`
- Produces: `cargo run --release --features lindera-unidic --example draft_findings -- <ディレクトリ> <ja|en>` が、文書ごとの局所の指摘数、閾値を外れた指標の件数、各指標の値を出力し、最後に中央値を出す

- [ ] **Step 1: ハーネスを書く**

`examples/structure_rate.rs` の構えに合わせる。ディレクトリと言語を引数に取り、`.md` を並べ替えて順に処理する。

文書ごとに `check::evaluate` を呼ぶ。`structure::check_universal` と `structure::check_lead` の結果を `report.local` へ連結する。`crates/suikou-cli/src/check.rs` の `analyze` が同じ順序で呼んでいる。

数え方は次のとおりとする。局所の指摘は `severity` が `Info` でない `LocalFinding` について `positions.len() + truncated` の総和を取る。文書指標は `severity` が `Info` でない `DocumentMetric` の件数を数える。併せて `check::measure` が返す値をすべて記録する。

出力は1行1文書のタブ区切りとし、最後に局所の指摘数と文書指標の件数の中央値、および各指標の中央値を表示する。

非空行が5行未満の文書は飛ばす。段落を持たない文書で中央値の計算が破綻しないよう、値が1件も集まらなかった指標は、中央値を省いて件数0と表示する。

- [ ] **Step 2: リポジトリの文書で動作を確認する**

Run: `cargo run --release --features lindera-unidic --example draft_findings -- docs/content/ja ja`
Expected: 7文書すべてに1行ずつ出力される。規則の名前ではなく、局所の指摘数が整数で表示される

- [ ] **Step 3: 計測済みの値を再現することを確認する**

Run: `cargo run --release --features lindera-unidic --example draft_findings -- corpus/cache/ai_docs_ja ja | tail -20`
Expected: 対象が 150 件。`ja.prose_ratio` の中央値が 0.39 前後、`ja.demonstrative_per_1k` が 2.0 前後。設計の実測値と一致すること

- [ ] **Step 4: 段落を持たない文書で異常終了しないことを確認する**

```sh
mkdir -p /tmp/dh && printf '# 題\n\n- 項目\n- 項目\n- 項目\n- 項目\n' > /tmp/dh/a.md
cargo run --release --features lindera-unidic --example draft_findings -- /tmp/dh ja
```
Expected: 異常終了せず、地の文を持たない文書として1行出力される

- [ ] **Step 5: 静的検査を通す**

Run: `cargo fmt --all && cargo clippy --all-targets -- -D warnings && cargo test --all`
Expected: すべて PASS

- [ ] **Step 6: コミットする**

```bash
git add crates/suikou-core/examples/draft_findings.rs
git commit -m "feat: 初稿の指摘数と指標の値を数えるハーネスを足す"
```

---

### Task 2: brief への行動の指示の追加

**Files:**
- Modify: `crates/suikou-cli/src/brief.rs:184-211`（`render_ja` の `Balanced`）、`:211` 以降（`Detailed`）、`:283-307`（`render_en` の `Balanced`）、`:308` 以降（`Detailed`）
- Modify: `crates/suikou-cli/src/brief.rs` の `mod tests`

**Interfaces:**
- Consumes: `Detail::{Concise, Balanced, Detailed}`、`render_ja(Detail) -> String`、`render_en(Detail) -> String`
- Produces: 追加した指示が `Balanced` と `Detailed` に現れ、`Concise` には現れない

- [ ] **Step 1: 失敗するテストを書く**

`brief.rs` の `mod tests` に置く。

```rust
// 読者が同一性を判断する手掛かりを保つ指示。ja.mattr100 を動かすことを狙う。
// 指標の名前は書かない。D-10 の区分は指標を書かないことであって、
// その指標を動かす行動を書かないことではない。
#[test]
fn balanced_and_detailed_ask_for_one_name_per_thing() {
    for d in [Detail::Balanced, Detail::Detailed] {
        assert!(render_ja(d).contains("同じ対象は同じ語で呼ぶ"), "{d:?}");
        assert!(render_en(d).contains("same name"), "{d:?}");
    }
    assert!(!render_ja(Detail::Concise).contains("同じ対象は同じ語で呼ぶ"));
    assert!(!render_en(Detail::Concise).contains("same name"));
}

// 直前の段落の主題を名詞で繰り返さず指示詞で指す指示。
// ja.demonstrative_per_1k を動かすことを狙う。
#[test]
fn balanced_and_detailed_ask_for_pointing_back() {
    for d in [Detail::Balanced, Detail::Detailed] {
        assert!(render_ja(d).contains("この"), "{d:?}");
        assert!(render_ja(d).contains("名詞で繰り返さない"), "{d:?}");
        assert!(render_en(d).contains("point back"), "{d:?}");
    }
    assert!(!render_ja(Detail::Concise).contains("名詞で繰り返さない"));
}

// 英語の出力に日本語が混ざらない。render_ja と render_en は独立している。
#[test]
fn the_english_brief_holds_no_japanese_instruction() {
    for d in [Detail::Concise, Detail::Balanced, Detail::Detailed] {
        let en = render_en(d);
        assert!(!en.contains("同じ対象は同じ語で呼ぶ"), "{d:?}");
        assert!(!en.contains("名詞で繰り返さない"), "{d:?}");
    }
}
```

- [ ] **Step 2: 失敗を確認する**

Run: `cargo test --all --bin suikou balanced_and_detailed`
Expected: FAIL。追加した3件のうち2件が `assert!` で失敗する

- [ ] **Step 3: 指示を追加する**

`render_ja` の `Balanced` と `Detailed`、`render_en` の `Balanced` と `Detailed` の4箇所へ追加する。`Concise` には追加しない。D-10 は構造の規則が concise で守られることを根拠に詳細度を分けており、語彙の指示を concise へ入れるとこの区分が崩れる。

日本語の文面は次の2件とする。

```
- 同じ対象は同じ語で呼ぶ。言い換えない。読者は2つの語が同じものを指すと判断できない。
- 段落の冒頭で直前の段落の主題を名詞で繰り返さない。この、その、これら で指す。
```

英語の文面は、`render_en` の実装済みの語調に合わせて作る。`same name` と `point back` を含めること。テストがその2語で固定している。

- [ ] **Step 4: 通ることを確認する**

Run: `cargo test --all --bin suikou balanced_and_detailed`
Expected: PASS（2件）

Run: `cargo test --all --bin suikou the_english_brief_holds_no_japanese`
Expected: PASS

- [ ] **Step 5: 禁止語のテストが通ったままであることを確認する**

Run: `cargo test --all --bin suikou does_not_mention_vocabulary_or_structure_metrics`
Expected: PASS。追加した文面に `MATTR`、`漢語率`、`連用中止`、`変動係数`、`テ形接続` のいずれも含まれないこと

- [ ] **Step 6: 詳細度の長さの順序が保たれることを確認する**

Run: `cargo test --all --bin suikou brief`
Expected: すべて PASS。`brief.rs:425` 付近が concise < balanced < detailed の順序を検証している

- [ ] **Step 7: 出力を読んで確認する**

Run: `cargo run -q --features lindera-unidic -- brief --doctype design --lang ja | tail -8`
Expected: 追加した2件が「生成するときに守ること」の末尾に出力される

- [ ] **Step 8: 静的検査を通す**

Run: `cargo fmt --all && cargo clippy --all-targets -- -D warnings && cargo test --all`
Expected: すべて PASS

- [ ] **Step 9: コミットする**

```bash
git add crates/suikou-cli/src/brief.rs
git commit -m "feat: 同じ語で呼ぶ指示と前を指す指示を brief に足す"
```

---

### Task 3: 執筆規約への反映

**Files:**
- Modify: `docs/content/ja/writing.md` の「遵守すべき記述ルール」
- Modify: `docs/content/en/writing.md` の対応箇所

**Interfaces:**
- Consumes: Task 2 で追加した2件の文面

- [ ] **Step 1: 日英の執筆規約に2件を追記する**

`brief` が出力する指示と文書の規約を一致させる。`docs/content/ja/writing.md` の「遵守すべき記述ルール」の一覧へ2項目を加える。箇条書きの末尾の形を、並んでいる項目に揃える。

併せて、この2件が指標を動かすことを狙う行動であり、指標の名前を `brief` に書かない方針は変わっていないことを1段落で述べる。D-10 への参照を含める。

- [ ] **Step 2: 検査する**

Run: `cargo run -q --features lindera-unidic -- check docs/content/ja/writing.md docs/content/en/writing.md --format json`
Expected: `severity` が `error` または `warning` の項目が0件。英語の `en.mattr100` は既知の未解消項目であり、変更前より悪化していないこと

- [ ] **Step 3: コミットする**

```bash
git add docs/
git commit -m "docs: 追加した2件の指示を執筆規約に反映する"
```

---

## 計画の外にある作業

**実験の実行。**TDD の対象ではない。Task 1 と Task 2 が揃ったあとに行う。同じ仕様から1条件20文書以上を生成し、`brief` のみの条件と、2件の指示を手でプロンプトへ入れた条件で、`draft_findings` の出力を比較する。中央値が重ならないことを求める。結果は決定の記録へ書く。

手で入れる形で測る理由は、hook の配送機構を作る前に内容の効果を確かめるためである。内容が効かなければ配送機構は無意味になる。

**hook の層。**別の計画とする。`suikou hook <イベント名>`、設定を書き出すサブコマンド、機械置換、置換の記録が入る。実験の結果が出てから着手する。

**段落単位の `ja.kango_ratio`。**消費する側が hook の層にあるため、そちらの計画に含める。本計画で作ると使われない。
