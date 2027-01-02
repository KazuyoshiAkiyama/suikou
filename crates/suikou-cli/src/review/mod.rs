//! `suikou review` の実装。
//!
//! ビルド済みの文書を配信しながら `<script>` を挿入し、コメントを受けて
//! 原文の位置へ解決し、`.suikou/review/` の TOML へ残す。
//!
//! 位置の解決は原文とコメントを受け取る純関数であり、サーバーを起動せずに
//! 単体でテストできる。設計は
//! `docs/superpowers/specs/2026-11-28-review-harness-design.md` にある。

pub mod diff;
pub mod http;
pub mod resolve;
pub mod store;

use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::io::{BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use self::http::Request;
use self::resolve::Located;
use self::store::{Comment, Review};

const SCRIPT: &str = include_str!("review.js");
const STYLE: &str = include_str!("review.css");

/// 錠を取る。毒を受けていても中身を取り戻す。
///
/// 要求ごとにスレッドを立てるため、1つの要求が落ちると錠が毒を受ける。
/// そのまま `expect` で落とすと、以後のすべての要求が応答を返さなくなる。
fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub struct Options {
    pub built: PathBuf,
    pub content: PathBuf,
    pub port: u16,
    pub base_path: Option<String>,
    pub list: bool,
    /// 変更を強調するときの基準の版。この版から変わった文を赤字にする。
    pub since: String,
}

/// 開いているレビュー。
struct State {
    dir: PathBuf,
    content: PathBuf,
    built: PathBuf,
    since: String,
    /// 記録の位置。最初のコメントで決まる。
    file: Option<PathBuf>,
    review: Review,
    next_id: u32,
}

pub fn run(opts: Options) -> Result<()> {
    let dir = PathBuf::from(".suikou/review");
    if opts.list {
        print!("{}", list(&dir, &opts.content)?);
        return Ok(());
    }
    let base = match &opts.base_path {
        Some(b) => normalize_base(b),
        None => http::detect_base_path(&opts.built),
    };
    let state = Arc::new(Mutex::new(State {
        dir,
        content: opts.content.clone(),
        built: opts.built.clone(),
        since: opts.since.clone(),
        file: None,
        review: Review {
            status: "open".into(),
            built: opts.built.display().to_string(),
            content: opts.content.display().to_string(),
            comment: Vec::new(),
        },
        next_id: 1,
    }));

    let listener = TcpListener::bind(("127.0.0.1", opts.port)).with_context(|| {
        crate::tr!(
            "{} 番で待ち受けられない",
            "cannot listen on port {}",
            opts.port
        )
    })?;
    // 0 番を指定された場合は OS が空いている番号を選ぶ。実際の番号を知らせる。
    let port = listener
        .local_addr()
        .context(crate::tr!(
            "待ち受けている番号を取得できない",
            "cannot get the listening port"
        ))?
        .port();
    eprintln!(
        "{}",
        crate::tr!(
            "レビューを受け付ける: http://127.0.0.1:{port}{base}",
            "serving the review at http://127.0.0.1:{port}{base}"
        )
    );
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let state = Arc::clone(&state);
        let base = base.clone();
        std::thread::spawn(move || {
            if let Err(e) = handle(stream, &state, &base) {
                eprintln!(
                    "{}",
                    crate::tr!("要求を処理できない: {e}", "cannot handle the request: {e}")
                );
            }
        });
    }
    Ok(())
}

fn normalize_base(b: &str) -> String {
    let t = b.trim_matches('/');
    if t.is_empty() {
        "/".into()
    } else {
        format!("/{t}/")
    }
}

/// 1つの接続を待つ時間の上限。名乗った長さの本文を送らない接続が、
/// スレッドを占めたまま残らないようにする。
const READ_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);

fn handle(mut stream: TcpStream, state: &Arc<Mutex<State>>, base: &str) -> Result<()> {
    stream
        .set_read_timeout(Some(READ_TIMEOUT))
        .context(crate::tr!(
            "読み取りの期限を設定できない",
            "cannot set the read timeout"
        ))?;
    let mut reader = BufReader::new(stream.try_clone().context(crate::tr!(
        "接続を複製できない",
        "cannot clone the connection"
    ))?);
    let Some(req) = http::read_request(&mut reader)? else {
        return Ok(());
    };
    let head_only = req.method == "HEAD";
    let mut req = req;
    if head_only {
        // 存在の確認は GET と同じ経路で判定し、本文だけを落とす。
        req.method = "GET".into();
    }
    let out = route(&req, state, base);
    let out = if head_only { head_of(&out) } else { out };
    stream
        .write_all(&out)
        .context(crate::tr!("応答を書けない", "cannot write the response"))?;
    stream
        .flush()
        .context(crate::tr!("応答を送れない", "cannot send the response"))
}

/// 応答から本文を落とし、頭だけを返す。
fn head_of(response: &[u8]) -> Vec<u8> {
    const SEP: &[u8] = b"\r\n\r\n";
    match response
        .windows(SEP.len())
        .position(|w| w == SEP)
        .map(|at| at + SEP.len())
    {
        Some(end) => response[..end].to_vec(),
        None => response.to_vec(),
    }
}

fn route(req: &Request, state: &Arc<Mutex<State>>, base: &str) -> Vec<u8> {
    let path = req.path.split(['?', '#']).next().unwrap_or("");
    match (req.method.as_str(), path) {
        ("GET", "/__review/review.js") => http::response(
            200,
            "application/javascript; charset=utf-8",
            SCRIPT.as_bytes(),
        ),
        ("GET", "/__review/comments") => {
            let s = lock(state);
            let list: Vec<Value> = s.review.comment.iter().map(as_json).collect();
            http::response(
                200,
                "application/json; charset=utf-8",
                Value::Array(list).to_string().as_bytes(),
            )
        }
        ("GET", "/__review/changes") => {
            let page = query_value(&req.path, "page").unwrap_or_default();
            let spans = changes_for(&page, state, base);
            let list: Vec<Value> = spans
                .iter()
                .map(|c| json!({ "text": c.text, "from": c.from, "len": c.len, "was": c.was }))
                .collect();
            http::response(
                200,
                "application/json; charset=utf-8",
                Value::Array(list).to_string().as_bytes(),
            )
        }
        ("POST", "/__review/comment") => {
            if !http::origin_ok(req) {
                return http::response(
                    403,
                    "text/plain; charset=utf-8",
                    "外部からの要求".as_bytes(),
                );
            }
            match add_comment(req, state, base) {
                Ok(c) => http::response(
                    200,
                    "application/json; charset=utf-8",
                    as_json(&c).to_string().as_bytes(),
                ),
                Err(e) => {
                    http::response(400, "text/plain; charset=utf-8", e.to_string().as_bytes())
                }
            }
        }
        ("POST", "/__review/delete") => {
            if !http::origin_ok(req) {
                return http::response(
                    403,
                    "text/plain; charset=utf-8",
                    "外部からの要求".as_bytes(),
                );
            }
            match delete_comment(req, state) {
                Ok(n) => http::response(
                    200,
                    "application/json; charset=utf-8",
                    json!({ "count": n }).to_string().as_bytes(),
                ),
                Err(e) => {
                    http::response(400, "text/plain; charset=utf-8", e.to_string().as_bytes())
                }
            }
        }
        ("POST", "/__review/finish") => {
            if !http::origin_ok(req) {
                return http::response(
                    403,
                    "text/plain; charset=utf-8",
                    "外部からの要求".as_bytes(),
                );
            }
            match finish(state) {
                Ok(n) => http::response(
                    200,
                    "application/json; charset=utf-8",
                    json!({ "count": n }).to_string().as_bytes(),
                ),
                Err(e) => {
                    http::response(400, "text/plain; charset=utf-8", e.to_string().as_bytes())
                }
            }
        }
        ("GET", p) => serve_file(p, state, base),
        _ => http::response(404, "text/plain; charset=utf-8", "無い".as_bytes()),
    }
}

/// 問い合わせの文字列から値を1つ取り出す。
fn query_value(path: &str, key: &str) -> Option<String> {
    let query = path.split_once('?')?.1;
    query
        .split('&')
        .filter_map(|kv| kv.split_once('='))
        .find(|(k, _)| *k == key)
        .map(|(_, v)| http::percent_decode(v))
}

/// ページに対応する原文について、基準の版から変わった範囲を返す。
///
/// 原文を特定できない場合と、git から基準の版を取れない場合は空を返す。
/// 強調は補助であり、出せないことで配信を止めない。
fn changes_for(page: &str, state: &Arc<Mutex<State>>, base: &str) -> Vec<diff::Span> {
    let (content, since) = {
        let s = lock(state);
        (s.content.clone(), s.since.clone())
    };
    let rel = page_rel(page, base);
    let Some(file) = resolve::source_file(&content, &rel) else {
        return Vec::new();
    };
    let Ok(new) = std::fs::read_to_string(&file) else {
        return Vec::new();
    };
    match diff::old_source(&file, &since) {
        Some(old) => diff::changed(&old, &new),
        None => Vec::new(),
    }
}

fn serve_file(path: &str, state: &Arc<Mutex<State>>, base: &str) -> Vec<u8> {
    let Some(rest) = path.strip_prefix(base.trim_end_matches('/')) else {
        return http::response(404, "text/plain; charset=utf-8", "接頭辞の外".as_bytes());
    };
    let built = lock(state).built.clone();
    let Some(file) = http::safe_path(&built, rest) else {
        return http::response(403, "text/plain; charset=utf-8", "成果物の外".as_bytes());
    };
    let Ok(bytes) = std::fs::read(&file) else {
        return http::response(404, "text/plain; charset=utf-8", "無い".as_bytes());
    };
    let kind = content_type(&file);
    if kind.starts_with("text/html") {
        let html = String::from_utf8_lossy(&bytes);
        let out = http::inject(&html, SCRIPT_TAG, STYLE);
        return http::response(200, kind, out.as_bytes());
    }
    http::response(200, kind, &bytes)
}

/// 本文へ入れるのは読み込みの指示だけとする。script の本体は別に配信する。
///
/// `insertAdjacentHTML` で作った script は実行されない。要素を組み立てて
/// 繋ぐ形にする。
const SCRIPT_TAG: &str = "var s=document.createElement('script');s.src='/__review/review.js';s.defer=true;document.head.appendChild(s);";

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "application/javascript; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "svg" => "image/svg+xml",
        "xml" => "application/xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "ico" => "image/x-icon",
        _ => "application/octet-stream",
    }
}

fn as_json(c: &Comment) -> Value {
    json!({
        "id": c.id,
        "page": c.page,
        "file": c.file,
        "line": c.line,
        "column": c.column,
        "scope": c.scope,
        "quote": c.quote,
        "body": c.body,
        "resolved": c.resolved,
        "candidates": c.candidates,
    })
}

fn add_comment(req: &Request, state: &Arc<Mutex<State>>, base: &str) -> Result<Comment> {
    let v: Value = serde_json::from_slice(&req.body)
        .context(crate::tr!("JSON を解釈できない", "cannot parse JSON"))?;
    let get = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let page = get("page");
    let quote = get("quote");
    if quote.is_empty() {
        anyhow::bail!(
            "{}",
            crate::tr!("選択された文字列が無い", "no text is selected")
        );
    }
    let block = get("block");

    let mut s = lock(state);
    let id = s.next_id;
    s.next_id += 1;

    let rel = page_rel(&page, base);
    let file = resolve::source_file(&s.content, &rel)
        .or_else(|| resolve::find_by_text(&s.content, &block));
    let mut comment = Comment {
        id,
        page: page.clone(),
        file: file.as_ref().map(|p| p.display().to_string()),
        line: None,
        column: None,
        scope: get("scope"),
        quote: quote.clone(),
        body: get("body"),
        block: block.clone(),
        before: get("before"),
        after: get("after"),
        resolved: false,
        candidates: Vec::new(),
    };
    if let Some(path) = &file {
        if let Ok(src) = std::fs::read_to_string(path) {
            match resolve::locate(&src, &quote, &block, &comment.before, &comment.after) {
                Located::Exact { line, column } => {
                    comment.line = Some(line);
                    comment.column = Some(column);
                    comment.resolved = true;
                }
                Located::Ambiguous { candidates } => comment.candidates = candidates,
                Located::Missing => {}
            }
        }
    }

    // 書き込み先が消えていれば、利用者が反映を終えて done/ へ移したときである。
    // そのまま書くと、退けた指摘が元の位置へ戻る。記憶も捨てて新しい記録を始める。
    if s.file.as_ref().is_some_and(|p| !p.exists()) {
        s.file = None;
        s.review.comment.clear();
        s.next_id = 2;
        comment.id = 1;
    }
    s.review.comment.push(comment.clone());
    let path = match &s.file {
        Some(p) => p.clone(),
        None => {
            let p = store::open_file(&s.dir, now_secs());
            s.file = Some(p.clone());
            p
        }
    };
    store::save(&path, &s.review)?;
    Ok(comment)
}

/// 画面の経路から、原文を探すための相対の経路を作る。
///
/// 接頭辞はコメントの `page` に含まれる。外さないと、接頭辞を持つサイトでは
/// 経路からの特定が必ず外れる。末尾の `index.html` も除く。
fn page_rel(page: &str, base: &str) -> String {
    let p = page.split(['?', '#']).next().unwrap_or("");
    let p = p.trim_end_matches("index.html");
    let p = p.trim_matches('/');
    let base = base.trim_matches('/');
    let rel = if base.is_empty() {
        p
    } else {
        p.strip_prefix(base).unwrap_or(p).trim_matches('/')
    };
    // 原文のディレクトリの外は探さない。
    if rel
        .split('/')
        .any(|seg| seg == ".." || seg.contains([':', '\\']))
    {
        return String::new();
    }
    rel.to_string()
}

/// 置いたコメントを1件取り消す。
fn delete_comment(req: &Request, state: &Arc<Mutex<State>>) -> Result<usize> {
    let v: Value = serde_json::from_slice(&req.body)
        .context(crate::tr!("JSON を解釈できない", "cannot parse JSON"))?;
    let id = v.get("id").and_then(|x| x.as_u64()).unwrap_or(0) as u32;
    let mut s = lock(state);
    s.review.comment.retain(|c| c.id != id);
    if let Some(path) = s.file.clone() {
        store::save(&path, &s.review)?;
    }
    Ok(s.review.comment.len())
}

fn finish(state: &Arc<Mutex<State>>) -> Result<usize> {
    let mut s = lock(state);
    let Some(path) = s.file.clone() else {
        anyhow::bail!("{}", crate::tr!("まだコメントが無い", "no comments yet"));
    };
    s.review.status = "ready".into();
    store::save(&path, &s.review)?;
    let n = s.review.comment.len();
    // 以後のコメントは別のファイルへ入れる。1回のレビューの範囲を境界で表す。
    s.file = None;
    s.review.status = "open".into();
    s.review.comment.clear();
    s.next_id = 1;
    Ok(n)
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// `done/` へ移していない記録を1行1件で出す。
pub fn list(dir: &Path, content_root: &Path) -> Result<String> {
    let mut out = String::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Ok(out);
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "toml"))
        .collect();
    files.sort();
    for f in files {
        // 1件が壊れていても他は出す。読めない記録のために全体が止まらない。
        let review = match store::load(&f) {
            Ok(r) => r,
            Err(e) => {
                out.push_str(&crate::tr!(
                    "[壊れている] {} — {e}\n",
                    "[broken] {} — {e}\n",
                    f.display()
                ));
                continue;
            }
        };
        for c in &review.comment {
            out.push_str(&line_for(&review.status, c, content_root));
            out.push('\n');
        }
    }
    Ok(out)
}

/// 1件の指摘の行。位置は保存した値ではなく `quote` から解決し直す。
fn line_for(status: &str, c: &Comment, content_root: &Path) -> String {
    let file = c
        .file
        .clone()
        .or_else(|| resolve::find_by_text(content_root, &c.block).map(|p| p.display().to_string()))
        .unwrap_or_else(|| "?".into());
    let (place, note) = match std::fs::read_to_string(&file) {
        Ok(src) => match resolve::locate(&src, &c.quote, &c.block, &c.before, &c.after) {
            Located::Exact { line, column } => (format!("{file}:{line}:{column}"), String::new()),
            Located::Ambiguous { candidates } => {
                // 候補が同じ行に集まるなら、行までは分かっている。
                let same = candidates
                    .first()
                    .filter(|n| candidates.iter().all(|m| m == *n));
                match same {
                    Some(n) => (format!("{file}:{n}:?"), String::new()),
                    None => (
                        format!("{file}:?"),
                        crate::tr!(
                            "（候補 {}）",
                            " (candidates {})",
                            candidates
                                .iter()
                                .map(|n| n.to_string())
                                .collect::<Vec<_>>()
                                .join(", ")
                        ),
                    ),
                }
            }
            Located::Missing => (format!("{file}:?"), "（原文に無い）".into()),
        },
        Err(_) => (format!("{file}:?"), "（読めない）".into()),
    };
    format!("[{status}] {place} [{}] {}{note}", c.scope, c.body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 毒を受けた錠からも状態を取り戻す() {
        let m = Arc::new(Mutex::new(7u32));
        let m2 = Arc::clone(&m);
        let _ = std::thread::spawn(move || {
            let _g = lock(&m2);
            panic!("わざと落とす");
        })
        .join();
        assert!(m.is_poisoned(), "錠が毒を受けている前提");
        assert_eq!(*lock(&m), 7, "毒を受けた錠から値を取り出せない");
    }

    #[test]
    fn 同じ行に候補が集まるときは行を出す() {
        let c = Comment {
            id: 1,
            page: "/ja/design/".into(),
            file: Some("無いファイル".into()),
            line: None,
            column: None,
            scope: "word".into(),
            quote: "項目".into(),
            body: "揃っていない".into(),
            block: "項目と項目".into(),
            before: String::new(),
            after: String::new(),
            resolved: false,
            candidates: vec![],
        };
        let dir =
            std::env::temp_dir().join(format!("suikou-review-sameline-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("a.md");
        std::fs::write(&src, "# 題\n\n項目と項目を並べる。\n").unwrap();
        let mut c = c;
        c.file = Some(src.display().to_string());
        let line = line_for("open", &c, &dir);
        assert!(
            line.contains(":3:?"),
            "行まで分かっているのに落ちている: {line}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
