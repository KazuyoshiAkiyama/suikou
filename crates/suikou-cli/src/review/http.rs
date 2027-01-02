//! 要求の解析、応答の組み立て、安全な経路、接頭辞の検出、script の挿入。
//!
//! HTTP/1.1 の一部だけを自前で実装する。扱うのは1接続1要求であり、
//! 応答には必ず `Connection: close` を付ける。`Transfer-Encoding` は
//! 扱わない。ブラウザーが送る要求はいずれも長さを持つ。

use anyhow::{Context, Result};
use std::io::BufRead;
use std::path::{Path, PathBuf};

/// 受け取った要求。
#[derive(Debug, Clone)]
pub struct Request {
    pub method: String,
    /// 問い合わせの文字列を含む生の経路。
    pub path: String,
    /// 名前は小文字へ畳む。
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

/// 本文の長さの上限。これを超える要求は読まない。
const MAX_BODY: usize = 1 << 20;

pub fn header(req: &Request, name: &str) -> Option<String> {
    req.headers
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.clone())
}

/// 1件の要求を読む。接続が閉じていれば `None` を返す。
pub fn read_request(stream: &mut impl BufRead) -> Result<Option<Request>> {
    let mut first = String::new();
    if stream.read_line(&mut first).context(crate::tr!(
        "要求の1行目を読めない",
        "cannot read the request line"
    ))? == 0
    {
        return Ok(None);
    }
    let mut parts = first.split_whitespace();
    let method = parts.next().unwrap_or_default().to_string();
    let path = parts.next().unwrap_or_default().to_string();
    if method.is_empty() || path.is_empty() {
        return Ok(None);
    }

    let mut headers = Vec::new();
    loop {
        let mut line = String::new();
        if stream
            .read_line(&mut line)
            .context(crate::tr!("ヘッダを読めない", "cannot read the headers"))?
            == 0
        {
            break;
        }
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty() {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            headers.push((k.trim().to_lowercase(), v.trim().to_string()));
        }
    }

    let len = headers
        .iter()
        .find(|(k, _)| k == "content-length")
        .and_then(|(_, v)| v.parse::<usize>().ok())
        .unwrap_or(0)
        .min(MAX_BODY);
    let mut body = vec![0u8; len];
    if len > 0 {
        stream
            .read_exact(&mut body)
            .context(crate::tr!("本文を読めない", "cannot read the body"))?;
    }
    Ok(Some(Request {
        method,
        path,
        headers,
        body,
    }))
}

/// 応答を組み立てる。
pub fn response(status: u16, content_type: &str, body: &[u8]) -> Vec<u8> {
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        _ => "Error",
    };
    let head = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let mut out = head.into_bytes();
    out.extend_from_slice(body);
    out
}

/// 配信してよいファイルの位置を返す。成果物の外を指す要求は `None` とする。
pub fn safe_path(root: &Path, url_path: &str) -> Option<PathBuf> {
    let path = url_path.split(['?', '#']).next().unwrap_or("");
    let path = percent_decode(path);
    let mut out = PathBuf::new();
    for seg in path.split('/') {
        match seg {
            "" | "." => continue,
            ".." => return None,
            s => {
                // Windows では `\` と `:` も区切りとして働く。`/` だけで
                // 数えると、`\..\..` が1つの区切りとして素通りする。
                if s.contains(['\0', '\\', ':']) {
                    return None;
                }
                out.push(s);
            }
        }
    }
    let joined = root.join(&out);
    // 末尾が `/` の要求と、拡張子を持たない要求はページとみなす。
    if path.ends_with('/') || out.extension().is_none() {
        return Some(joined.join("index.html"));
    }
    Some(joined)
}

pub fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
            if let Ok(v) = u8::from_str_radix(hex, 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// ビルド時に与えた URL の接頭辞を成果物から読み取る。
///
/// `sitemap.xml` を第一の手掛かりとする。Zensical も Hugo もこのファイルを
/// 出す。無ければ `index.html` の `canonical` を見る。
pub fn detect_base_path(built_root: &Path) -> String {
    if let Ok(xml) = std::fs::read_to_string(built_root.join("sitemap.xml")) {
        let paths: Vec<String> = xml
            .split("<loc>")
            .skip(1)
            .filter_map(|s| s.split("</loc>").next())
            .filter_map(url_path)
            .collect();
        if let Some(p) = common_dir(&paths) {
            return back_off(built_root, &p, &paths);
        }
    }
    if let Ok(html) = std::fs::read_to_string(built_root.join("index.html")) {
        if let Some(p) = canonical_path(&html) {
            return p;
        }
    }
    "/".to_string()
}

/// 接頭辞を、成果物の中で実在する経路になるまで戻す。
///
/// 表紙が一覧に載らない成果物では、最長共通接頭辞がページ側のディレクトリまで
/// 伸びる。そのまま配信すると、すべてのページが見つからなくなる。
fn back_off(built_root: &Path, base: &str, paths: &[String]) -> String {
    let Some(sample) = paths.first() else {
        return base.to_string();
    };
    let mut candidate = base.to_string();
    loop {
        if resolves(built_root, &candidate, sample) {
            return candidate;
        }
        if candidate == "/" {
            // どの長さでも成果物の中のファイルに届かない。成果物が無い場所で
            // 検出した場合がこれに当たる。計算した値をそのまま返す。
            return base.to_string();
        }
        let trimmed = candidate.trim_end_matches('/');
        candidate = match trimmed.rfind('/') {
            Some(at) if at > 0 => format!("{}/", &trimmed[..at]),
            _ => "/".to_string(),
        };
    }
}

/// 接頭辞を外した経路が、成果物の中のファイルを指すかどうか。
fn resolves(built_root: &Path, base: &str, sample: &str) -> bool {
    let rest = match sample.strip_prefix(base.trim_end_matches('/')) {
        Some(r) => r,
        None => return false,
    };
    match safe_path(built_root, rest) {
        Some(p) => p.is_file(),
        None => false,
    }
}

fn canonical_path(html: &str) -> Option<String> {
    let at = html.find("rel=\"canonical\"")?;
    let rest = &html[at..];
    let href = rest.find("href=\"")? + 6;
    let end = rest[href..].find('"')? + href;
    url_path(&rest[href..end])
}

/// 絶対 URL から経路の部分を取り出す。
fn url_path(url: &str) -> Option<String> {
    let url = url.trim();
    let rest = match url.find("://") {
        Some(i) => &url[i + 3..],
        None => return Some(url.to_string()),
    };
    let at = rest.find('/')?;
    Some(rest[at..].to_string())
}

/// 経路の最長共通接頭辞を `/` までで切って返す。
fn common_dir(paths: &[String]) -> Option<String> {
    let first = paths.first()?;
    let mut shared: Vec<&str> = first.split('/').collect();
    for p in paths.iter().skip(1) {
        let segs: Vec<&str> = p.split('/').collect();
        let keep = shared
            .iter()
            .zip(segs.iter())
            .take_while(|(a, b)| a == b)
            .count();
        shared.truncate(keep);
    }
    let joined = shared.join("/");
    Some(if joined.is_empty() {
        "/".to_string()
    } else if joined.ends_with('/') {
        joined
    } else {
        format!("{joined}/")
    })
}

/// 書き込みの要求が同じ端末から来たかどうか。
///
/// 待ち受けを `127.0.0.1` に限るだけでは、利用者が開いている別のページからの
/// 書き込みと、名前解決を差し替える経路を防げない。
pub fn origin_ok(req: &Request) -> bool {
    if let Some(origin) = header(req, "origin") {
        return host_is_local(&origin);
    }
    match header(req, "host") {
        Some(host) => host_is_local(&host),
        None => false,
    }
}

fn host_is_local(host_or_origin: &str) -> bool {
    let v = host_or_origin
        .trim()
        .trim_start_matches("http://")
        .trim_start_matches("https://");
    let authority = v.split('/').next().unwrap_or("");
    let host = match authority.strip_prefix('[') {
        Some(ipv6) => ipv6.split(']').next().unwrap_or(""),
        None => authority.split(':').next().unwrap_or(""),
    };
    host == "127.0.0.1" || host == "localhost" || host == "::1"
}

/// 本文の終端の直前へ様式と script を入れる。
pub fn inject(html: &str, script: &str, style: &str) -> String {
    match html.rfind("</body>") {
        Some(at) => {
            let mut out = String::with_capacity(html.len() + script.len() + style.len() + 64);
            out.push_str(&html[..at]);
            out.push_str("<style>");
            out.push_str(style);
            out.push_str("</style>\n<script>");
            out.push_str(script);
            out.push_str("</script>\n");
            out.push_str(&html[at..]);
            out
        }
        None => html.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(headers: &[(&str, &str)]) -> Request {
        Request {
            method: "POST".into(),
            path: "/__review/comment".into(),
            headers: headers
                .iter()
                .map(|(k, v)| (k.to_lowercase(), v.to_string()))
                .collect(),
            body: Vec::new(),
        }
    }

    #[test]
    fn 要求の1行目とヘッダと本文を読む() {
        let raw = "POST /__review/comment HTTP/1.1\r\nHost: 127.0.0.1:1414\r\nContent-Length: 5\r\n\r\nhello";
        let mut cur = std::io::BufReader::new(raw.as_bytes());
        let r = read_request(&mut cur).unwrap().unwrap();
        assert_eq!(r.method, "POST");
        assert_eq!(r.path, "/__review/comment");
        assert_eq!(r.body, b"hello");
        assert_eq!(header(&r, "host").as_deref(), Some("127.0.0.1:1414"));
    }

    #[test]
    fn 成果物の外を指す経路を拒む() {
        let root = Path::new("/tmp/suikou-built");
        assert_eq!(safe_path(root, "/../etc/passwd"), None);
        assert_eq!(safe_path(root, "/ja/../../etc/passwd"), None);
        assert_eq!(safe_path(root, "/%2e%2e/etc/passwd"), None);
        assert_eq!(
            safe_path(root, "/ja/design/"),
            Some(root.join("ja/design/index.html"))
        );
        assert_eq!(
            safe_path(root, "/assets/x.css?v=1"),
            Some(root.join("assets/x.css"))
        );
    }

    #[test]
    fn 別の区切りを使う経路も拒む() {
        let root = Path::new("/tmp/suikou-built");
        // Windows では \\ が区切りになる。区切りを / だけで数えると素通りする。
        assert_eq!(safe_path(root, "/%5C..%5C..%5Cwindows%5Cwin.ini"), None);
        assert_eq!(safe_path(root, "/C:/windows/win.ini"), None);
        assert_eq!(safe_path(root, "/a%00b.css"), None);
    }

    #[test]
    fn 接頭辞をサイトマップから取る() {
        let dir =
            std::env::temp_dir().join(format!("suikou-review-base-sitemap-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("sitemap.xml"),
            "<urlset><url><loc>https://e.com/suikou/</loc></url><url><loc>https://e.com/suikou/ja/design/</loc></url></urlset>",
        )
        .unwrap();
        assert_eq!(detect_base_path(&dir), "/suikou/");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn サイトマップが無ければ_canonical_を見る() {
        let dir = std::env::temp_dir().join(format!(
            "suikou-review-base-canonical-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("index.html"),
            "<html><head><link rel=\"canonical\" href=\"https://e.com/suikou/\"></head><body></body></html>",
        )
        .unwrap();
        assert_eq!(detect_base_path(&dir), "/suikou/");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn 表紙が載らない一覧では接頭辞を後退させる() {
        let dir =
            std::env::temp_dir().join(format!("suikou-review-base-nocover-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("ja/design")).unwrap();
        std::fs::write(dir.join("ja/design/index.html"), "<html></html>").unwrap();
        // 表紙が載っておらず、すべてのページが /suikou/ja/ の下にある。
        std::fs::write(
            dir.join("sitemap.xml"),
            "<urlset><url><loc>https://e.com/suikou/ja/design/</loc></url></urlset>",
        )
        .unwrap();
        // 成果物の中に ja/design/index.html があるため、接頭辞は /suikou/ である。
        assert_eq!(detect_base_path(&dir), "/suikou/");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn 手掛かりが無ければ根とする() {
        let dir =
            std::env::temp_dir().join(format!("suikou-review-base-none-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(detect_base_path(&dir), "/");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn 外から名乗る要求を拒む() {
        assert!(origin_ok(&req(&[("Origin", "http://127.0.0.1:1414")])));
        assert!(origin_ok(&req(&[("Origin", "http://localhost:1414")])));
        assert!(!origin_ok(&req(&[("Origin", "http://evil.example")])));
        assert!(!origin_ok(&req(&[("Host", "suikou.example")])));
        // Origin を持たない要求は Host で判定する。
        assert!(origin_ok(&req(&[("Host", "127.0.0.1:1414")])));
        assert!(origin_ok(&req(&[("Host", "[::1]:1414")])));
        assert!(origin_ok(&req(&[("Origin", "http://[::1]:1414")])));
    }

    #[test]
    fn 本文の末尾へ_script_を入れる() {
        let html = "<html><body><p>本文</p></body></html>";
        let out = inject(html, "console.log(1)", "p{}");
        assert!(out.contains("<style>p{}</style>"));
        assert!(out.contains("console.log(1)"));
        assert!(out.find("console.log(1)").unwrap() < out.find("</body>").unwrap());
        // 終端を持たない応答は変えない。
        assert_eq!(inject("<p>かけら</p>", "x", "y"), "<p>かけら</p>");
    }

    #[test]
    fn 応答は接続を閉じる() {
        let out = String::from_utf8(response(200, "text/plain", b"ok")).unwrap();
        assert!(out.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(out.contains("Connection: close\r\n"));
        assert!(out.contains("Content-Length: 2\r\n"));
        assert!(out.ends_with("\r\n\r\nok"));
    }
}
