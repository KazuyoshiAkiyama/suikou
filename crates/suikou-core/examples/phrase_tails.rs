//! 文末と文頭の形態素の並びを出力する。ドキュメントタイプごとの言い回しの収集で使う。
//!
//! ```sh
//! cargo run --release --features lindera-unidic --example phrase_tails -- \
//!     corpus/cache/qiita_ja > tails.tsv
//! ```
//!
//! 文書ごとに、句点で終わる文の末尾の形態素（最大 TAIL 個）と、
//! 文頭から最初の読点までの形態素（最大 HEAD 個）を、タブ区切りで出力する。
//! 列は、ファイルの経路、種別（T は文末、H は文頭）、`表層/品詞` を空白で繋いだ並びである。
//! 集計は `research/phrases/extract_ja.py` が行う。形態素の境界で切るために、この例を経由する。

use std::io::Write;
use std::path::{Path, PathBuf};
use suikou_core::markdown::Document;
use suikou_core::tokenizer::{LinderaMorphology, Morphology, Token};

const TAIL: usize = 8;
const HEAD: usize = 5;

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if path.is_dir() {
            files(&path, out);
        } else if path.extension().is_some_and(|x| x == "md") {
            out.push(path);
        }
    }
}

fn join(tokens: &[Token]) -> String {
    tokens
        .iter()
        .map(|t| format!("{}/{}", t.surface, t.pos1))
        .collect::<Vec<_>>()
        .join(" ")
}

fn main() -> anyhow::Result<()> {
    let morph = LinderaMorphology::new()?;
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    for dir in std::env::args().skip(1) {
        let mut paths = Vec::new();
        files(Path::new(&dir), &mut paths);
        paths.sort();
        for path in paths {
            let Ok(src) = std::fs::read_to_string(&path) else {
                continue;
            };
            let doc = Document::parse(&src);
            let tokens = morph.tokenize(&doc.body());
            let mut sentence: Vec<Token> = Vec::new();
            for token in tokens {
                let breaks = token.surface.contains('\n');
                let ends = token.surface == "。";
                if !breaks && !ends {
                    // 空白と、行頭に残る記号は文に入れない。
                    if !token.surface.trim().is_empty() {
                        sentence.push(token);
                    }
                    continue;
                }
                if ends && sentence.len() >= 3 {
                    let from = sentence.len().saturating_sub(TAIL);
                    writeln!(out, "{}\tT\t{}", path.display(), join(&sentence[from..]))?;
                }
                if sentence.len() >= 3 {
                    if let Some(at) = sentence.iter().position(|t| t.surface == "、") {
                        if (1..=HEAD).contains(&at) {
                            writeln!(out, "{}\tH\t{}", path.display(), join(&sentence[..at]))?;
                        }
                    }
                }
                sentence.clear();
            }
        }
    }
    Ok(())
}
