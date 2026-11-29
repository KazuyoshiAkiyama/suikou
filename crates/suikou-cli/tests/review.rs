//! `suikou review` のサーバーへ `std::net` で要求を送る結合テスト。
//!
//! 素材は Zensical 0.1.4 の出力である。HTML と sitemap.xml だけを置き、
//! 様式と script は含めない。Zensical の実行環境をテストの前提にしない。

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/zensical")
}

/// 起動した子を試験の終わりで必ず止める。
struct Server {
    child: std::process::Child,
    port: u16,
    work: PathBuf,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// サーバーを起動し、待ち受けが始まるまで待つ。
///
/// 番号は一度結びつけて放した口から取るため、放してから子が結びつけるまでの
/// 間に他の試験が同じ番号を取りうる。その場合は子が終了するので、別の番号で
/// やり直す。待たずに要求を送ると接続を拒まれる。
fn start(name: &str) -> Server {
    // 名前を一意にする。固定の名前だと、並行して動かしたときに衝突する。
    let work = std::env::temp_dir().join(format!("suikou-review-it-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).unwrap();

    let mut last = String::new();
    for attempt in 1..=5 {
        let port = free_port();
        let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_suikou"))
            .current_dir(&work)
            .arg("review")
            .arg(fixture().join("site"))
            .arg("--content")
            .arg(fixture().join("content"))
            .arg("--port")
            .arg(port.to_string())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("suikou review を起動できない");

        let began = std::time::Instant::now();
        let mut ready = false;
        while began.elapsed() < std::time::Duration::from_secs(20) {
            if TcpStream::connect(("127.0.0.1", port)).is_ok() {
                ready = true;
                break;
            }
            // 子が終わっていれば待っても無駄である。番号の取り合いに負けた場合がこれに当たる。
            if matches!(child.try_wait(), Ok(Some(_))) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        if ready {
            return Server { child, port, work };
        }
        let _ = child.kill();
        if let Some(mut err) = child.stderr.take() {
            let mut text = String::new();
            let _ = err.read_to_string(&mut text);
            last = text;
        }
        let _ = child.wait();
        eprintln!("{name}: {port} 番で起動できない。{attempt} 回目を試す");
    }
    panic!("サーバーを起動できない: {last}");
}

fn free_port() -> u16 {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let p = l.local_addr().unwrap().port();
    drop(l);
    p
}

/// 記録の置き場。
fn review_dir(s: &Server) -> PathBuf {
    s.work.join(".suikou/review")
}

struct Reply {
    status: u16,
    body: String,
}

fn send(port: u16, raw: &str) -> Reply {
    let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
    s.write_all(raw.as_bytes()).unwrap();
    s.flush().unwrap();
    let mut buf = Vec::new();
    s.read_to_end(&mut buf).unwrap();
    let text = String::from_utf8_lossy(&buf).into_owned();
    let mut reader = BufReader::new(text.as_bytes());
    let mut first = String::new();
    reader.read_line(&mut first).unwrap();
    let status: u16 = first.split_whitespace().nth(1).unwrap().parse().unwrap();
    let body = text.split_once("\r\n\r\n").map(|(_, b)| b).unwrap_or("");
    Reply {
        status,
        body: body.to_string(),
    }
}

fn get(port: u16, path: &str) -> Reply {
    send(
        port,
        &format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"),
    )
}

fn post(port: u16, path: &str, body: &str) -> Reply {
    send(
        port,
        &format!(
            "POST {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nOrigin: http://127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        ),
    )
}

#[test]
fn 素材のページを配信し_script_を入れる() {
    let s = start("serve");
    let r = get(s.port, "/suikou/ja/design/");
    assert_eq!(r.status, 200);
    assert!(r.body.contains("語彙の指標"), "本文が配信されていない");
    assert!(
        r.body.contains("__review/review.js"),
        "script が挿入されていない"
    );
}

#[test]
fn 接頭辞の外は見つからない() {
    let s = start("prefix");
    assert_eq!(get(s.port, "/ja/design/").status, 404);
    assert_eq!(get(s.port, "/suikou/../../etc/passwd").status, 403);
}

#[test]
fn コメントを受けて位置を解決する() {
    let s = start("comment");
    let body = r#"{"page":"/suikou/ja/design/","scope":"word","quote":"body()","block":"語彙の指標が箇条書きを含める理由は、body() を読むためである。","before":"、","after":" を読む","body":"この語を置き換える"}"#;
    let r = post(s.port, "/__review/comment", body);
    assert_eq!(r.status, 200);
    assert!(r.body.contains("\"resolved\":true"), "{}", r.body);

    let files: Vec<PathBuf> = std::fs::read_dir(review_dir(&s))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "toml"))
        .collect();
    assert_eq!(files.len(), 1, "記録が1件だけ作られる");
    let toml = std::fs::read_to_string(&files[0]).unwrap();
    assert!(toml.contains("ja/design.md"), "{toml}");
    assert!(toml.contains("line = 8"), "{toml}");
    assert!(toml.contains("status = \"open\""), "{toml}");
}

#[test]
fn 位置が決まらないコメントも残る() {
    let s = start("ambiguous");
    let body = r#"{"page":"/suikou/ja/design/","scope":"word","quote":"項目","block":"項目のひとつ 項目のふたつ","before":"","after":"","body":"揃っていない"}"#;
    assert_eq!(post(s.port, "/__review/comment", body).status, 200);
    let files: Vec<PathBuf> = std::fs::read_dir(review_dir(&s))
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    let toml = std::fs::read_to_string(&files[0]).unwrap();
    assert!(toml.contains("resolved = false"), "{toml}");
    // 配列の整形は toml の実装による。表記ではなく値で確かめる。
    let flat: String = toml.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(flat.contains("candidates = [ 10, 11, ]"), "{flat}");
}

#[test]
fn 外から名乗る書き込みを拒む() {
    let s = start("origin");
    let body = r#"{"page":"/suikou/ja/design/","scope":"word","quote":"項目","block":"","before":"","after":"","body":"x"}"#;
    let r = send(
        s.port,
        &format!(
            "POST /__review/comment HTTP/1.1\r\nHost: 127.0.0.1\r\nOrigin: http://evil.example\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        ),
    );
    assert_eq!(r.status, 403);
}

#[test]
fn 完了で_status_が_ready_になる() {
    let s = start("finish");
    let body = r#"{"page":"/suikou/ja/design/","scope":"word","quote":"body()","block":"語彙の指標が箇条書きを含める理由は、body() を読むためである。","before":"","after":"","body":"x"}"#;
    assert_eq!(post(s.port, "/__review/comment", body).status, 200);
    assert_eq!(post(s.port, "/__review/finish", "{}").status, 200);
    let files: Vec<PathBuf> = std::fs::read_dir(review_dir(&s))
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    let toml = std::fs::read_to_string(&files[0]).unwrap();
    assert!(toml.contains("status = \"ready\""), "{toml}");
}

#[test]
fn 置いたコメントを読み戻せる() {
    let s = start("list");
    let body = r#"{"page":"/suikou/ja/design/","scope":"word","quote":"body()","block":"語彙の指標が箇条書きを含める理由は、body() を読むためである。","before":"","after":"","body":"読み戻しの確認"}"#;
    assert_eq!(post(s.port, "/__review/comment", body).status, 200);
    let r = get(s.port, "/__review/comments");
    assert_eq!(r.status, 200);
    assert!(r.body.contains("読み戻しの確認"), "{}", r.body);
}

#[test]
fn 原文がずれても_quote_から再度解決する() {
    let work = std::env::temp_dir().join("suikou-review-it-relocate");
    let _ = std::fs::remove_dir_all(&work);
    let content = work.join("content/ja");
    std::fs::create_dir_all(&content).unwrap();
    let dir = work.join(".suikou/review");
    std::fs::create_dir_all(&dir).unwrap();

    // 原文の該当の段落は6行目にある。
    std::fs::write(
        content.join("design.md"),
        "# 設計\n\n足した段落である。\n\n足した段落である。\n\n語彙の指標を読む。\n",
    )
    .unwrap();
    // 記録の側は、まだ段落を足す前の 3 行目を指している。
    std::fs::write(
        dir.join("2026-11-29-0120.toml"),
        "status = \"ready\"\nbuilt = \"site\"\ncontent = \"content\"\n\n[[comment]]\nid = 1\npage = \"/ja/design/\"\nfile = \"CONTENT/ja/design.md\"\nline = 3\ncolumn = 1\nscope = \"line\"\nquote = \"語彙の指標を読む\"\nbody = \"結論を先に置く\"\nblock = \"語彙の指標を読む。\"\nbefore = \"\"\nafter = \"。\"\nresolved = true\ncandidates = []\n"
            .replace("CONTENT", &work.join("content").display().to_string()),
    )
    .unwrap();

    let out = std::process::Command::new(env!("CARGO_BIN_EXE_suikou"))
        .current_dir(&work)
        .args(["review", "--list", "--content"])
        .arg(work.join("content"))
        .output()
        .expect("suikou review --list を動かせない");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains(":7:1"), "現在の行を出していない: {text}");
    assert!(text.contains("[ready]"), "状態を出していない: {text}");
    assert!(text.contains("結論を先に置く"), "{text}");
    let _ = std::fs::remove_dir_all(&work);
}

#[test]
fn 完了の後に置いたコメントは先の記録を消さない() {
    let s = start("after-finish");
    let body = r#"{"page":"/suikou/ja/design/","scope":"word","quote":"body()","block":"語彙の指標が箇条書きを含める理由は、body() を読むためである。","before":"","after":"","body":"1件目"}"#;
    assert_eq!(post(s.port, "/__review/comment", body).status, 200);
    assert_eq!(post(s.port, "/__review/finish", "{}").status, 200);
    let after = r#"{"page":"/suikou/ja/design/","scope":"word","quote":"項目","block":"項目のひとつ 項目のふたつ","before":"","after":"","body":"2件目"}"#;
    assert_eq!(post(s.port, "/__review/comment", after).status, 200);

    let files: Vec<PathBuf> = std::fs::read_dir(review_dir(&s))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "toml"))
        .collect();
    assert_eq!(files.len(), 2, "完了した記録とは別のファイルへ入る");
    // 名前の並び順には依存しない。中身で見分ける。
    let bodies: Vec<String> = files
        .iter()
        .map(|p| std::fs::read_to_string(p).unwrap())
        .collect();
    let done = bodies
        .iter()
        .find(|b| b.contains("1件目"))
        .expect("先の記録が消えている");
    assert!(done.contains("status = \"ready\""), "{done}");
    let next = bodies
        .iter()
        .find(|b| b.contains("2件目"))
        .expect("後の記録が無い");
    assert!(next.contains("status = \"open\""), "{next}");
}

#[test]
fn 置いたコメントを消せる() {
    let s = start("delete");
    let body = r#"{"page":"/suikou/ja/design/","scope":"word","quote":"body()","block":"語彙の指標が箇条書きを含める理由は、body() を読むためである。","before":"","after":"","body":"消す対象"}"#;
    assert_eq!(post(s.port, "/__review/comment", body).status, 200);
    assert_eq!(post(s.port, "/__review/delete", r#"{"id":1}"#).status, 200);
    let r = get(s.port, "/__review/comments");
    assert!(!r.body.contains("消す対象"), "{}", r.body);
    let files: Vec<PathBuf> = std::fs::read_dir(review_dir(&s))
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    let toml = std::fs::read_to_string(&files[0]).unwrap();
    assert!(!toml.contains("消す対象"), "{toml}");
}

#[test]
fn 本文を送らない接続を待ち続けない() {
    let s = start("timeout");
    let mut sock = TcpStream::connect(("127.0.0.1", s.port)).unwrap();
    // 長さを多めに名乗り、本文を送らない。
    sock.write_all(
        b"POST /__review/comment HTTP/1.1\r\nHost: 127.0.0.1\r\nOrigin: http://127.0.0.1\r\nContent-Length: 500\r\n\r\n",
    )
    .unwrap();
    sock.flush().unwrap();
    sock.set_read_timeout(Some(std::time::Duration::from_secs(20)))
        .unwrap();
    let began = std::time::Instant::now();
    let mut buf = Vec::new();
    // サーバーが諦めて接続を閉じれば、読み取りは終わる。
    let _ = sock.read_to_end(&mut buf);
    assert!(
        began.elapsed() < std::time::Duration::from_secs(20),
        "接続を待ち続けている"
    );
}

#[test]
fn 存在の確認にも応じる() {
    let s = start("head");
    let r = send(
        s.port,
        "HEAD /suikou/ja/design/ HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
    );
    assert_eq!(r.status, 200);
    assert!(r.body.is_empty(), "本文を返している");
}

#[test]
fn 反映して退けた記録を書き戻さない() {
    let s = start("moved-away");
    let body = r#"{"page":"/suikou/ja/design/","scope":"word","quote":"body()","block":"語彙の指標が箇条書きを含める理由は、body() を読むためである。","before":"","after":"","body":"反映済みの指摘"}"#;
    assert_eq!(post(s.port, "/__review/comment", body).status, 200);

    // 利用者が反映を終え、記録を done/ へ移した状況を作る。
    let dir = review_dir(&s);
    let first: PathBuf = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.extension().is_some_and(|e| e == "toml"))
        .unwrap();
    std::fs::create_dir_all(dir.join("done")).unwrap();
    std::fs::rename(&first, dir.join("done").join(first.file_name().unwrap())).unwrap();

    // 次のコメントは新しい記録へ入る。退けた記録を書き戻さない。
    let next = r#"{"page":"/suikou/ja/design/","scope":"word","quote":"項目","block":"項目のひとつ 項目のふたつ","before":"","after":"","body":"新しい指摘"}"#;
    assert_eq!(post(s.port, "/__review/comment", next).status, 200);

    let files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "toml"))
        .collect();
    assert_eq!(files.len(), 1, "記録が1件だけ残る: {files:?}");
    let toml = std::fs::read_to_string(&files[0]).unwrap();
    assert!(
        !toml.contains("反映済みの指摘"),
        "退けた指摘が戻っている: {toml}"
    );
    assert!(toml.contains("新しい指摘"), "{toml}");
}

/// 作業用のリポジトリを作り、素材の原文を入れて1回コミットする。
fn repo_with_fixture(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("suikou-review-git-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("content/ja")).unwrap();
    std::fs::copy(
        fixture().join("content/ja/design.md"),
        dir.join("content/ja/design.md"),
    )
    .unwrap();
    let git = |args: &[&str]| {
        let ok = std::process::Command::new("git")
            .arg("-C")
            .arg(&dir)
            .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
            .args(args)
            .output()
            .expect("git を動かせない")
            .status
            .success();
        assert!(ok, "git {args:?} が失敗した");
    };
    git(&["init", "-q"]);
    git(&["add", "."]);
    git(&["commit", "-q", "-m", "base"]);
    dir
}

fn start_with_content(name: &str, content: &Path) -> Server {
    let work = std::env::temp_dir().join(format!("suikou-review-it-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).unwrap();
    for _ in 0..5 {
        let port = free_port();
        let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_suikou"))
            .current_dir(&work)
            .arg("review")
            .arg(fixture().join("site"))
            .arg("--content")
            .arg(content)
            .arg("--port")
            .arg(port.to_string())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("suikou review を起動できない");
        let began = std::time::Instant::now();
        while began.elapsed() < std::time::Duration::from_secs(20) {
            if TcpStream::connect(("127.0.0.1", port)).is_ok() {
                return Server { child, port, work };
            }
            if matches!(child.try_wait(), Ok(Some(_))) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let _ = child.kill();
        let _ = child.wait();
    }
    panic!("サーバーを起動できない");
}

#[test]
fn コミットしていない変更だけを返す() {
    let repo = repo_with_fixture("changes");
    let file = repo.join("content/ja/design.md");
    let src = std::fs::read_to_string(&file).unwrap();
    std::fs::write(
        &file,
        src.replace("項目のふたつ", "項目のふたつ\n\n主題は省略して引き継ぐ。"),
    )
    .unwrap();
    let s = start_with_content("changes", &repo.join("content"));
    let r = get(s.port, "/__review/changes?page=/suikou/ja/design/");
    assert_eq!(r.status, 200);
    assert!(r.body.contains("主題は省略して引き継ぐ。"), "{}", r.body);
    assert!(
        !r.body.contains("語彙の指標"),
        "変えていない文を返している: {}",
        r.body
    );
    let _ = std::fs::remove_dir_all(&repo);
}

#[test]
fn 変更が無ければ空を返す() {
    let repo = repo_with_fixture("nochange");
    let s = start_with_content("nochange", &repo.join("content"));
    let r = get(s.port, "/__review/changes?page=/suikou/ja/design/");
    assert_eq!(r.status, 200);
    assert_eq!(r.body.trim(), "[]");
    let _ = std::fs::remove_dir_all(&repo);
}
