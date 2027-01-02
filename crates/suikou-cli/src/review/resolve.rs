//! URL から原文の特定と、原文の中の位置の特定。純関数だけを置く。
//!
//! 照合に `Block::text` を使わない。`text` はインラインコードを削除するため、
//! 画面へ出ている文字列と一致しない。このリポジトリの `design.md` では、
//! 182行のうち30行がインラインコードを含む。`raw` から記法だけを除いた
//! 文字列を作って照合する。

use std::path::{Path, PathBuf};
use suikou_core::markdown::Document;

/// 位置の解決の結果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Located {
    /// 1始まりの行と列。列は `raw` の中の文字数で数える。
    Exact { line: usize, column: usize },
    /// 一意に決まらない場合の行番号。
    Ambiguous { candidates: Vec<usize> },
    /// 原文に無い。
    Missing,
}

/// 前後の文脈を照合に使う長さ。長くすると記法の差で外れる。
const CONTEXT: usize = 8;

/// URL から接頭辞を除いた相対の経路に対応する原文を探す。
///
/// 既定の言語のページでは、URL に言語の区切りが現れない構成がある。
/// そのため `--content` の直下のディレクトリも候補として試す。
/// 生成器の設定ファイルは読まない。
pub fn source_file(content_root: &Path, rel: &str) -> Option<PathBuf> {
    let rel = rel.trim_matches('/');
    for c in candidates_for(content_root, rel) {
        if c.is_file() {
            return Some(real(c));
        }
    }
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(content_root)
        .ok()?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    for d in dirs {
        for c in candidates_for(&d, rel) {
            if c.is_file() {
                return Some(real(c));
            }
        }
    }
    None
}

/// シンボリックリンクを実ファイルへ解決する。
///
/// レビューのときだけツリーの外の文書を並べる場合、作業用のツリーにはリンクを置く。
/// 記録に残す経路と、git から取る基準の版は、リンクではなく実ファイルを指す必要がある。
/// 作業ディレクトリの下にある場合は相対の経路へ直し、記録の形を他の文書とそろえる。
fn real(path: PathBuf) -> PathBuf {
    let is_link = std::fs::symlink_metadata(&path).is_ok_and(|m| m.file_type().is_symlink());
    if !is_link {
        return path;
    }
    let Ok(target) = path.canonicalize() else {
        return path;
    };
    let here = std::env::current_dir().and_then(|d| d.canonicalize());
    match here {
        Ok(here) => target
            .strip_prefix(&here)
            .map(Path::to_path_buf)
            .unwrap_or(target),
        Err(_) => target,
    }
}

fn candidates_for(root: &Path, rel: &str) -> Vec<PathBuf> {
    if rel.is_empty() {
        return vec![root.join("index.md"), root.join("_index.md")];
    }
    vec![
        root.join(format!("{rel}.md")),
        root.join(rel).join("index.md"),
        // Hugo の節の索引。生成器を問わないため両方を見る。
        root.join(rel).join("_index.md"),
    ]
}

/// 本文の照合で原文を探す。経路から特定できなかった場合に使う。
pub fn find_by_text(content_root: &Path, block: &str) -> Option<PathBuf> {
    let want = normalize(block);
    if want.is_empty() {
        return None;
    }
    for path in markdown_files(content_root) {
        let Ok(src) = std::fs::read_to_string(&path) else {
            continue;
        };
        if groups(&src).iter().any(|g| g.joined == want) {
            return Some(path);
        }
    }
    None
}

fn markdown_files(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        let mut paths: Vec<PathBuf> = entries.filter_map(|e| e.ok()).map(|e| e.path()).collect();
        paths.sort();
        for p in paths {
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|e| e == "md") {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

/// 空行で区切られない行の連なり。画面では1つの段落に見える。
struct Group {
    /// 記法を除き空白を畳んだ本文。
    joined: String,
    /// 1始まりの行番号と、その行の `raw`。
    lines: Vec<(usize, String)>,
}

fn groups(source: &str) -> Vec<Group> {
    let doc = Document::parse(source);
    let mut out: Vec<Group> = Vec::new();
    for b in &doc.blocks {
        let plain_line = plain(&b.raw);
        if b.blank_before || out.is_empty() {
            out.push(Group {
                joined: plain_line.clone(),
                lines: vec![(b.line, b.raw.clone())],
            });
        } else {
            let g = out.last_mut().expect("直前の連なりがある");
            g.joined.push(' ');
            g.joined.push_str(&plain_line);
            g.lines.push((b.line, b.raw.clone()));
        }
    }
    for g in &mut out {
        g.joined = normalize(&g.joined);
    }
    out.extend(code_groups(source, &doc.code_lines));
    out
}

/// 符号の領域を1つの範囲として作る。
///
/// 前処理が符号の領域を改行へ置き換えるため、ブロックの配列には現れない。
/// 画面には出ているため、ここで素の行から組み立てる。
fn code_groups(source: &str, code_lines: &[usize]) -> Vec<Group> {
    let raw: Vec<&str> = source.lines().collect();
    let mut out = Vec::new();
    let mut run: Vec<usize> = Vec::new();
    let mut flush = |run: &mut Vec<usize>| {
        if run.is_empty() {
            return;
        }
        let lines: Vec<(usize, String)> = run
            .iter()
            .filter(|n| !is_fence(raw.get(**n - 1).unwrap_or(&"")))
            .map(|n| (*n, raw[*n - 1].to_string()))
            .collect();
        if !lines.is_empty() {
            let joined = normalize(
                &lines
                    .iter()
                    .map(|(_, l)| l.as_str())
                    .collect::<Vec<_>>()
                    .join(" "),
            );
            out.push(Group { joined, lines });
        }
        run.clear();
    };
    for n in code_lines {
        if run.last().is_some_and(|p| *n != p + 1) {
            flush(&mut run);
        }
        run.push(*n);
    }
    flush(&mut run);
    out
}

fn is_fence(line: &str) -> bool {
    let t = line.trim();
    t.starts_with("```") || t.starts_with("~~~")
}

/// 原文を、画面に出る形の文へ分ける。変更の比較に使う。
pub fn units(source: &str) -> Vec<String> {
    let mut out = Vec::new();
    for g in groups(source) {
        // 表は行ごとに比べる。まとめて比べると、1行の変更で表の全体が変更になる。
        // 区切りの行は画面に出ないため除く。
        if g.lines
            .iter()
            .all(|(_, raw)| raw.trim_start().starts_with('|'))
        {
            for (_, raw) in &g.lines {
                let row = plain(raw);
                if !row.chars().all(|c| matches!(c, '-' | ':' | ' ')) {
                    out.push(row);
                }
            }
            continue;
        }
        let cs: Vec<char> = g.joined.chars().collect();
        let mut cur = String::new();
        for (i, c) in cs.iter().enumerate() {
            cur.push(*c);
            let end = matches!(c, '。' | '！' | '？')
                || (matches!(c, '.' | '!' | '?')
                    && cs.get(i + 1).is_none_or(|n| n.is_whitespace()));
            if end {
                let t = cur.trim();
                if !t.is_empty() {
                    out.push(t.to_string());
                }
                cur.clear();
            }
        }
        let t = cur.trim();
        if !t.is_empty() {
            out.push(t.to_string());
        }
    }
    out
}

/// 選択された文字列の位置を原文の中から探す。
pub fn locate(source: &str, quote: &str, block: &str, before: &str, after: &str) -> Located {
    if quote.is_empty() {
        return Located::Missing;
    }
    let want = normalize(block);
    let all = groups(source);
    let matched: Vec<&Group> = all.iter().filter(|g| g.joined == want).collect();
    // 段落が1つも一致しない場合に限り、文書の全体から探す。表のセルのように
    // 画面の区切りと原文の区切りが違う選択は、この経路でしか解決できない。
    let scope: Vec<&Group> = if matched.is_empty() {
        all.iter().collect()
    } else {
        matched
    };

    let mut hits: Vec<(usize, usize, bool)> = Vec::new();
    for g in scope {
        for (line, raw) in &g.lines {
            // 探索は記法を除いた側で行う。文脈は画面の文字列から来るため、
            // 記法が隣にある行では生の行と合わない。
            let shown = plain(raw);
            let mut from = 0;
            let mut nth = 0usize;
            while let Some(at) = shown[from..].find(quote) {
                let start = from + at;
                let fits = context_fits(&shown, start, quote.len(), before, after);
                let column = column_in_raw(raw, quote, nth)
                    .unwrap_or_else(|| shown[..start].chars().count() + 1);
                hits.push((*line, column, fits));
                from = start + quote.len();
                nth += 1;
            }
        }
    }
    if hits.is_empty() {
        return Located::Missing;
    }
    let fitting: Vec<&(usize, usize, bool)> = hits.iter().filter(|h| h.2).collect();
    if fitting.len() == 1 {
        return Located::Exact {
            line: fitting[0].0,
            column: fitting[0].1,
        };
    }
    if hits.len() == 1 {
        return Located::Exact {
            line: hits[0].0,
            column: hits[0].1,
        };
    }
    let mut candidates: Vec<usize> = hits.iter().map(|h| h.0).collect();
    candidates.dedup();
    Located::Ambiguous { candidates }
}

/// 生の行の中で、`nth` 番目の `quote` が始まる列を返す。
///
/// 記法を除くと文字が減るだけであり、出現の順序は変わらない。そのため
/// 除いた側で数えた順序を、生の行へそのまま当てられる。
fn column_in_raw(raw: &str, quote: &str, nth: usize) -> Option<usize> {
    let mut from = 0;
    for _ in 0..nth {
        let at = raw[from..].find(quote)?;
        from += at + quote.len();
    }
    let at = raw[from..].find(quote)?;
    Some(raw[..from + at].chars().count() + 1)
}

/// 前後の文脈が原文の該当箇所と合うかどうか。
///
/// 文脈は画面の文字列から来るため、記法の分だけ原文とずれる。末尾と先頭の
/// 数文字だけを見る。どちらも空の場合は判定しない。
fn context_fits(raw: &str, start: usize, len: usize, before: &str, after: &str) -> bool {
    if before.is_empty() && after.is_empty() {
        return false;
    }
    let left = &raw[..start];
    let right = &raw[start + len..];
    let b = tail(before, CONTEXT);
    let a = head(after, CONTEXT);
    let b_ok = b.is_empty() || left.ends_with(&b);
    let a_ok = a.is_empty() || right.starts_with(&a);
    b_ok && a_ok
}

fn tail(s: &str, n: usize) -> String {
    let count = s.chars().count();
    s.chars().skip(count.saturating_sub(n)).collect()
}

fn head(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// Markdown の記法を除き、符号の中身は残す。
///
/// 画面に出ている文字列へ近づけるための変換であり、`Block::text` とは
/// 目的が違う。`text` は計測のために符号を除く。
pub fn plain(raw: &str) -> String {
    let mut s = raw.trim().to_string();
    // 見出し、引用、箇条書きの印。
    s = s.trim_start_matches('#').to_string();
    s = s.trim_start_matches('>').to_string();
    let t = s.trim_start();
    if let Some(rest) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) {
        s = rest.to_string();
    } else {
        let digits: String = t.chars().take_while(|c| c.is_ascii_digit()).collect();
        if !digits.is_empty() {
            if let Some(rest) = t[digits.len()..].strip_prefix(". ") {
                s = rest.to_string();
            }
        }
    }
    // 表の区切り。
    s = s.replace('|', " ");
    // 強調と符号の印。中身は残す。
    s = s.replace("**", "").replace('`', "");
    // 連結。行き先は画面に出ないため、印ごと落とす。
    s = strip_links(&s);
    normalize(&s)
}

/// `[文字列](行き先)` を文字列だけにする。行き先は画面に出ない。
fn strip_links(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(open) = rest.find('[') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find(']') else {
            out.push_str(&rest[open..]);
            return out;
        };
        out.push_str(&after[..close]);
        let tail = &after[close + 1..];
        rest = match tail.strip_prefix('(') {
            Some(target) => match target.find(')') {
                Some(end) => &target[end + 1..],
                None => tail,
            },
            None => tail,
        };
    }
    out.push_str(rest);
    out
}

/// 空白を畳み、両端の空白を除く。
pub fn normalize(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const SRC: &str = "---\ntitle: \"設計\"\n---\n\n# 設計\n\n語彙の指標が箇条書きを含める理由は、`body()` を読むためである。\n\n- 項目のひとつ\n- 項目のふたつ\n";

    // レビューのときだけツリーの外の文書（README など）を並べる場合、作業用の
    // ツリーにはシンボリックリンクを置く。記録と差分は実ファイルを指す必要がある。
    #[cfg(unix)]
    #[test]
    fn シンボリックリンクは実ファイルへ解決する() {
        let dir =
            std::env::temp_dir().join(format!("suikou-review-symlink-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("content/outside")).unwrap();
        std::fs::write(dir.join("README.md"), "# 題\n\n本文である。\n").unwrap();
        std::os::unix::fs::symlink(dir.join("README.md"), dir.join("content/outside/readme.md"))
            .unwrap();
        let found = source_file(&dir.join("content"), "outside/readme").unwrap();
        assert_eq!(found, dir.join("README.md").canonicalize().unwrap());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn インラインコードを含む段落でも位置が決まる() {
        let block = "語彙の指標が箇条書きを含める理由は、body() を読むためである。";
        match locate(SRC, "body()", block, "、", " を読む") {
            Located::Exact { line, .. } => assert_eq!(line, 7),
            other => panic!("位置が決まらない: {other:?}"),
        }
    }

    #[test]
    fn 同じ語が複数あるときは候補を返す() {
        let block = "項目のひとつ\n項目のふたつ";
        match locate(SRC, "項目", block, "", "") {
            Located::Ambiguous { candidates } => assert_eq!(candidates, vec![9, 10]),
            other => panic!("候補を返さない: {other:?}"),
        }
    }

    #[test]
    fn 前後の文脈で候補が1つに絞れる() {
        let block = "項目のひとつ\n項目のふたつ";
        match locate(SRC, "項目", block, "", "のひとつ") {
            Located::Exact { line, .. } => assert_eq!(line, 9),
            other => panic!("絞れない: {other:?}"),
        }
    }

    const LINKED: &str =
        "# 設計\n\n語彙の指標は[検査](../check/)を通る。\n\n語彙の指標は検査を通る。\n";

    // 3行目と5行目の本文は画面では同じに見える。選択はリンクを持つ3行目から来ている。
    #[test]
    fn リンクの有無だけが違う段落を取り違えない() {
        let block = "語彙の指標は検査を通る。";
        let found = locate(LINKED, "検査", block, "語彙の指標は", "を通る。");
        assert!(
            matches!(&found, Located::Ambiguous { candidates } if *candidates == [3, 5])
                || matches!(found, Located::Exact { line: 3, .. }),
            "{found:?}"
        );
    }

    const FENCED: &str = "# 手順\n\n次を動かす。\n\n```sh\nsuikou check docs/design.md\n```\n";

    #[test]
    fn コードブロックの中も位置が決まる() {
        match locate(
            FENCED,
            "docs/design.md",
            "suikou check docs/design.md",
            "check ",
            "",
        ) {
            Located::Exact { line, .. } => assert_eq!(line, 6),
            other => panic!("符号の領域を解決できない: {other:?}"),
        }
    }

    #[test]
    fn 原文に無い選択は見つからない() {
        assert!(matches!(
            locate(SRC, "存在しない語", "語彙の指標が", "", ""),
            Located::Missing
        ));
    }

    #[test]
    fn 言語のディレクトリを順に試す() {
        let dir =
            std::env::temp_dir().join(format!("suikou-review-resolve-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("ja")).unwrap();
        std::fs::create_dir_all(dir.join("en/guide")).unwrap();
        std::fs::write(dir.join("ja/design.md"), SRC).unwrap();
        std::fs::write(dir.join("en/guide/index.md"), "# Guide\n").unwrap();
        std::fs::write(dir.join("index.md"), "# 表紙\n").unwrap();

        assert_eq!(
            source_file(&dir, "ja/design"),
            Some(dir.join("ja/design.md"))
        );
        // 言語の区切りが URL に無い場合は、直下のディレクトリを試す。
        assert_eq!(source_file(&dir, "design"), Some(dir.join("ja/design.md")));
        assert_eq!(
            source_file(&dir, "en/guide"),
            Some(dir.join("en/guide/index.md"))
        );
        assert_eq!(source_file(&dir, ""), Some(dir.join("index.md")));
        assert_eq!(source_file(&dir, "無い"), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn 本文の照合で原文を探せる() {
        let dir =
            std::env::temp_dir().join(format!("suikou-review-find-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("ja")).unwrap();
        std::fs::write(dir.join("ja/design.md"), SRC).unwrap();
        let block = "語彙の指標が箇条書きを含める理由は、body() を読むためである。";
        assert_eq!(find_by_text(&dir, block), Some(dir.join("ja/design.md")));
        assert_eq!(find_by_text(&dir, "どこにも無い本文"), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn 空白の違いを無視して照合する() {
        assert_eq!(normalize("  語彙の  指標 \n が "), "語彙の 指標 が");
    }
}
