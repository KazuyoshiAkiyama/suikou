# レビュー機構の実装計画

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** ビルド済みの文書をブラウザーで読みながら語・行・ブロックへコメントを置き、それを原文の位置へ解決して `.suikou/review/` の TOML へ残す `suikou review` を作る。

**Architecture:** `suikou review` は静的配信のサーバーであり、HTML を返すときに `<script>` を挿入する。コメントは POST で受け、位置を解決して TOML へ書く。位置の解決は原文とコメントを受け取る純関数であり、サーバーを起動せずに単体でテストできる。

**Tech Stack:** Rust 1.98.1、`std::net`、既存の依存（`serde`、`serde_json`、`toml`、`clap`、`anyhow`）。JavaScript は `include_str!` で埋め込む1ファイル。

**Spec:** `docs/superpowers/specs/2026-11-28-review-harness-design.md`

## Global Constraints

- 依存クレートを増やさない。dev-dependencies も増やさない。このリポジトリは dev-dependencies を1件も持たない。
- `suikou-core` の公開 API を広げない。素の行のインデックスは `suikou-cli` 側に置く。
- 原文を変更しない。書き込む先は `.suikou/review/` の下だけとする。
- 待ち受けは `127.0.0.1` に限る。`Origin` と `Host` が `127.0.0.1` と `localhost` 以外を名乗る要求は拒否する。
- 配信の対象はビルド成果物のディレクトリの内側に限る。`..` を含む要求は拒否する。
- 第一の対象は Zensical、第二の対象は Hugo とする。
- 文書の規約は `CLAUDE.md` に従う。コメントと文書は日本語で書く。

## Review Focus

- 同じ語が1つの段落に複数ある選択。`candidates` に行番号を並べ、`resolved = false` とする（Task 2）。
- 原文を書き換えた後の `--list`。保存した `line` ではなく `quote` から再度解決する（Task 6）。
- 配信するディレクトリの外を指す要求。`..` と絶対パスを拒否する（Task 3）。
- `sitemap.xml` を持たない成果物。`<link rel="canonical">` を見て、どちらも無ければ `/` とする（Task 3）。
- インラインコードとコードブロックを含む選択。`text` ではなく `raw` の行で照合する（Task 2）。

---

## File Structure

| ファイル | 責務 |
|---|---|
| `crates/suikou-cli/src/review/mod.rs` | `run(Options)`。サーバーの起動、要求の振り分け、`--list` |
| `crates/suikou-cli/src/review/resolve.rs` | URL から原文の特定、原文の中の位置の特定。純関数のみ |
| `crates/suikou-cli/src/review/store.rs` | コメントの型、TOML の読み書き、ファイル名の日時 |
| `crates/suikou-cli/src/review/http.rs` | 要求の解析、応答の組み立て、安全な経路、接頭辞の検出、script の挿入 |
| `crates/suikou-cli/src/review/review.js` | 画面。選択、吹き出し、一覧、完了 |
| `crates/suikou-cli/tests/fixtures/zensical/` | Zensical 0.1.4 の出力と、その原文の Markdown |
| `crates/suikou-cli/tests/review.rs` | サーバーへ `std::net` で要求を送る結合テスト |

---

### Task 1: コメントの型と TOML の読み書き

**Files:**
- Create: `crates/suikou-cli/src/review/store.rs`
- Modify: `crates/suikou-cli/src/main.rs`（`mod review;` を追加する）

**Interfaces:**
このタスクが後続へ与える型と関数を挙げる。
  - `pub struct Comment { pub id: u32, pub page: String, pub file: Option<String>, pub line: Option<usize>, pub column: Option<usize>, pub scope: String, pub quote: String, pub body: String, pub block: String, pub before: String, pub after: String, pub resolved: bool, pub candidates: Vec<usize> }`
  - `pub struct Review { pub status: String, pub built: String, pub content: String, pub comment: Vec<Comment> }`
  - `pub fn load(path: &Path) -> Result<Review>`
  - `pub fn save(path: &Path, review: &Review) -> Result<()>`
  - `pub fn stamp(epoch_secs: u64) -> String`
  - `pub fn open_file(dir: &Path, epoch_secs: u64) -> PathBuf`

`stamp` は `"2026-11-29-0120"` の形を返す。協定世界時で換算する。`open_file` は `dir/<stamp>.toml` を返す。

- [ ] **Step 1: 最初に失敗するテストを書く**

```rust
#[test]
fn 日時の印は協定世界時で作る() {
    assert_eq!(stamp(0), "1970-01-01-0000");
    assert_eq!(stamp(1_764_381_600), "2026-11-29-02000".trim_end_matches('0').to_string() + "00");
}

#[test]
fn 保存した内容を読み戻せる() {
    // Comment を1件持つ Review を save し、load した結果が等しいこと。
    // candidates が空のときも、値のあるときも確認する。
}
```

- [ ] **Step 2: テストが失敗することを確認する**

Run: `cargo test -p suikou-cli review::store`
Expected: FAIL（モジュールが無い）

- [ ] **Step 3: `store.rs` を実装する**

`stamp` は `days = secs / 86400` と `civil_from_days` で年月日を出す。閏年を含む日付の換算を自前で書く。`chrono` は追加しない。

`Comment` と `Review` に `serde::{Serialize, Deserialize}` を導出し、`toml::to_string_pretty` と `toml::from_str` を使う。`baseline.rs` と同じ形にする。

- [ ] **Step 4: テストが成功することを確認する**

Run: `cargo test -p suikou-cli review::store`
Expected: PASS

- [ ] **Step 5: コミットする**

```bash
git add crates/suikou-cli/src/review/store.rs crates/suikou-cli/src/main.rs
git commit -m "feat(review): コメントの型と TOML の読み書きを足す"
```

---

### Task 2: 位置の解決

**Files:**
- Create: `crates/suikou-cli/src/review/resolve.rs`

**Interfaces:**
このタスクが使うものは次のとおりである。`suikou_core::markdown::Document`（`parse`、`Block { line, raw, text, kind }`）
このタスクが後続へ与える型と関数を挙げる。
  - `pub enum Located { Exact { line: usize, column: usize }, Ambiguous { candidates: Vec<usize> }, Missing }`
  - `pub fn source_file(content_root: &Path, rel: &str) -> Option<PathBuf>`
  - `pub fn find_by_text(content_root: &Path, block: &str) -> Option<PathBuf>`
  - `pub fn locate(source: &str, quote: &str, block: &str, before: &str, after: &str) -> Located`
  - `pub fn normalize(s: &str) -> String`

`source_file` の `rel` は、URL から接頭辞を除いた相対の経路である。`normalize` は空白を畳み、両端の空白を除去する。

`source_file` の探索の順序は、`<root>/<rel>.md`、`<root>/<rel>/index.md`、`<root>` 直下の各ディレクトリ `<d>` について `<root>/<d>/<rel>.md` と `<root>/<d>/<rel>/index.md` とする。`rel` が空のときは `<root>/index.md` とする。

`locate` は、`Document::parse` が返すブロックのうち空行で区切られない連なりを1つの範囲として扱い、範囲の `raw` を連結した文字列を `normalize` して `block` と照合する。一致した範囲の中で `quote` を探し、複数あるときは `before` と `after` で絞る。絞れないときは候補の行番号を返す。

- [ ] **Step 1: 最初に失敗するテストを書く**

```rust
const SRC: &str = "---\ntitle: \"設計\"\n---\n\n# 設計\n\n語彙の指標が箇条書きを含める理由は、`body()` を読むためである。\n\n- 項目のひとつ\n- 項目のふたつ\n";

#[test]
fn インラインコードを含む段落でも位置が決まる() {
    // quote = "body()" で Exact { line: 7, .. } を返すこと。
    // text からは code span が除かれるため、raw で照合しなければ失敗する。
}

#[test]
fn 同じ語が複数あるときは候補を返す() {
    // 「項目」を quote に与えると Ambiguous { candidates: vec![9, 10] } を返すこと。
}

#[test]
fn 前後の文脈で候補が1つに絞れる() {
    // 「項目」に before = "- " / after = "のひとつ" を与えると Exact { line: 9, .. }。
}

#[test]
fn 言語のディレクトリを順に試す() {
    // content/ja/design.md がある木に対し、rel = "design" で ja/design.md を返すこと。
}
```

- [ ] **Step 2: テストが失敗することを確認する**

Run: `cargo test -p suikou-cli review::resolve`
Expected: FAIL

- [ ] **Step 3: `resolve.rs` を実装する**

- [ ] **Step 4: テストが成功することを確認する**

Run: `cargo test -p suikou-cli review::resolve`
Expected: PASS

- [ ] **Step 5: コミットする**

---

### Task 3: HTTP の土台、接頭辞の検出、静的配信

**Files:**
- Create: `crates/suikou-cli/src/review/http.rs`

**Interfaces:**
このタスクが後続へ与える型と関数を挙げる。
  - `pub struct Request { pub method: String, pub path: String, pub headers: Vec<(String, String)>, pub body: Vec<u8> }`
  - `pub fn read_request(stream: &mut impl BufRead) -> Result<Option<Request>>`
  - `pub fn response(status: u16, content_type: &str, body: &[u8]) -> Vec<u8>`
  - `pub fn safe_path(root: &Path, url_path: &str) -> Option<PathBuf>`
  - `pub fn detect_base_path(built_root: &Path) -> String`
  - `pub fn origin_ok(req: &Request) -> bool`
  - `pub fn inject(html: &str, script: &str, style: &str) -> String`

`response` は `Connection: close` を必ず付ける。`detect_base_path` は先頭と末尾に `/` を持つ形で返す。

`detect_base_path` は `sitemap.xml` の全 `<loc>` の経路の最長共通接頭辞を `/` までで切って返す。ファイルが無ければ `index.html` の `<link rel="canonical">` の経路を返す。どちらも無ければ `/` を返す。

`inject` は `</body>` の直前へ `<style>` と `<script>` を入れる。`</body>` が無い応答には何も入れない。

- [ ] **Step 1: 最初に失敗するテストを書く**

```rust
#[test]
fn 成果物の外を指す経路を拒む() {
    // "/../../etc/passwd"、"/%2e%2e/", 絶対パスのいずれも None を返すこと。
}

#[test]
fn 接頭辞をサイトマップから取る() {
    // <loc>https://e.com/suikou/</loc> と <loc>https://e.com/suikou/ja/design/</loc>
    // を持つ sitemap.xml から "/suikou/" を返すこと。
}

#[test]
fn サイトマップが無ければ canonical を見る() {
    // index.html の <link rel="canonical" href="https://e.com/suikou/"> から "/suikou/"。
}

#[test]
fn 外から名乗る要求を拒む() {
    // Origin: http://evil.example は false、http://127.0.0.1:1414 は true。
}

#[test]
fn 本文の末尾へ script を入れる() {
    // "</body>" を持たない入力は変化しないこと。
}
```

- [ ] **Step 2: テストが失敗することを確認する**

Run: `cargo test -p suikou-cli review::http`
Expected: FAIL

- [ ] **Step 3: `http.rs` を実装する**

要求の解析は1行目と空行までのヘッダを読み、`Content-Length` があればその数だけ本文を読む。`Transfer-Encoding` は扱わない。ブラウザーからの要求はいずれも長さを持つ。

- [ ] **Step 4: テストが成功することを確認する**

- [ ] **Step 5: コミットする**

---

### Task 4: サーバーと要求の振り分け

**Files:**
- Create: `crates/suikou-cli/src/review/mod.rs`
- Create: `crates/suikou-cli/tests/fixtures/zensical/`（`site/` と `content/`）
- Create: `crates/suikou-cli/tests/review.rs`
- Modify: `crates/suikou-cli/src/main.rs`（`Command::Review` を追加する）

**Interfaces:**
このタスクが使うものは次のとおりである。Task 1 の `store`、Task 2 の `resolve`、Task 3 の `http`
このタスクが後続へ与える型と関数を挙げる。
  - `pub struct Options { pub built: PathBuf, pub content: PathBuf, pub port: u16, pub base_path: Option<String>, pub list: bool }`
  - `pub fn run(opts: Options) -> Result<()>`

経路の割り当ては次のとおりとする。`GET /__review/review.js` は埋め込んだ script、`GET /__review/comments` は開いているファイルの JSON、`POST /__review/comment` はコメントの追加、`POST /__review/finish` は `status` を `ready` にする。それ以外は静的配信とし、`text/html` の応答にだけ script を挿入する。

接続ごとにスレッドを立て、応答に `Connection: close` を付ける。

素材は `zensical build` の出力から HTML と `sitemap.xml` だけを取り、`site/` へ置く。原文は `content/ja/design.md` と `content/en/design.md` とし、インラインコードを含む段落、箇条書き、コードブロック、入れ子のディレクトリのページを含める。

- [ ] **Step 1: 最初に失敗する結合テストを書く**

```rust
// tests/review.rs
#[test]
fn 素材のページを配信し script を入れる() {
    // サーバーをスレッドで起動し、GET /suikou/ja/design/ を送る。
    // 200 であること、本文に "__review/review.js" を含むこと。
}

#[test]
fn コメントを受けて位置を解決する() {
    // POST /__review/comment に quote と block を与えると、
    // .suikou/review/<印>.toml に file と line を持つ1件が書かれること。
}

#[test]
fn 完了で status が ready になる() {
}
```

- [ ] **Step 2: テストが失敗することを確認する**

Run: `cargo test -p suikou-cli --test review`
Expected: FAIL

- [ ] **Step 3: `mod.rs` と CLI の引数を実装する**

```
suikou review <built> --content <dir> [--port 1414] [--base-path /suikou/] [--list]
```

- [ ] **Step 4: テストが成功することを確認する**

- [ ] **Step 5: コミットする**

---

### Task 5: 画面

**Files:**
- Create: `crates/suikou-cli/src/review/review.js`

**Interfaces:**
このタスクが使うものは次のとおりである。`GET /__review/comments`、`POST /__review/comment`、`POST /__review/finish`

本文の容れ物は `article.md-content__inner`、`article`、`main` の順に探す。選択が確定したら、選択の文字列、容れ物の中で最も近いブロック要素の `textContent`、前後40文字、推定した単位を持つ吹き出しを出す。単位の推定は、選択がブロックの全体なら `block`、句点か改行を含むなら `line`、それ以外は `word` とする。

コメントを置いた箇所へ下線を引く。`GET /__review/comments` の結果から、ページを開き直したときも下線を戻す。右下の枠に件数と、位置が決まらなかった件数を出す。

挿入する HTML は `textContent` で作る。受け取った本文を HTML として解釈しない。

- [ ] **Step 1: 画面を Playwright で確認する**

`zensical serve` ではなく `suikou review` で素材を配信し、段落を選択して吹き出しが出ること、コメントを置くと下線が出ることを撮影して確認する。

- [ ] **Step 2: コミットする**

---

### Task 6: `--list` と再解決

**Files:**
- Modify: `crates/suikou-cli/src/review/mod.rs`

**Interfaces:**
このタスクが後続へ与えるものは次のとおりである。`pub fn list(dir: &Path, content_root: &Path) -> Result<String>`

`done/` へ移していないすべてのファイルを読み、各コメントについて `quote` から位置を再度解決する。行の形は次のとおりとする。

```
[ready] docs/content/ja/design.md:124:1 [block] 理由より先に結論を置いてほしい
[open]  docs/content/ja/design.md:?     [word]  この語は前段と揃っていない（候補 218, 274, 301）
```

- [ ] **Step 1: 最初に失敗するテストを書く**

```rust
#[test]
fn 原文がずれても quote から再度解決する() {
    // 保存した line を 1 にしておき、原文の該当行が後ろへ動いていても
    // 現在の行番号を出すこと。
}
```

- [ ] **Step 2: テストが失敗することを確認する**

- [ ] **Step 3: `list` を実装する**

- [ ] **Step 4: テストが成功することを確認する**

- [ ] **Step 5: コミットする**

---

### Task 7: 文書への反映

**Files:**
- Modify: `docs/content/ja/design.md`、`docs/content/en/design.md`（CLI 仕様の節）
- Modify: `README.md`、`README.ja.md`
- Modify: `CLAUDE.md`（レビューの手順）
- Modify: `TASKS.md`

`suikou review` の使い方と、コメントを反映する手順を書く。反映の後は `.suikou/review/done/` へ移すことを明記する。

- [ ] **Step 1: 文書を書く**

- [ ] **Step 2: 規約の検査が通ることを確認する**

Run: `./target/release/suikou check <各ファイル> --format text | grep -c ':[0-9]*:[0-9]*:'`
Expected: 0

- [ ] **Step 3: コミットする**
