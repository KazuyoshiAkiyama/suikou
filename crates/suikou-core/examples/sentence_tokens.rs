//! 文ごとの形態素を出力する。ドキュメントタイプごとの文の型の収集で使う。
//!
//! ```sh
//! cargo run --release --features lindera-unidic --example sentence_tokens -- \
//!     corpus/cache/qiita_ja > sentences.tsv
//! ```
//!
//! 句点で終わる文ごとに1行を出力する。列は、ファイルの経路と、
//! `表層/品詞/品詞細分類/活用形/語彙素` を空白で繋いだ並びである。
//! 集計は `research/phrases/frames_ja.py` が行う。形態素の境界と品詞で文の骨組みを取り出すために、
//! この例を経由する。

use std::io::Write;
use std::path::{Path, PathBuf};
use suikou_core::markdown::Document;
use suikou_core::tokenizer::{LinderaMorphology, Morphology, Token};

/// これより長い文は、型として数えるには個別の内容が多すぎる。
const MAX_TOKENS: usize = 60;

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

fn field(s: &str) -> String {
    // 区切りに使う文字が形態素に含まれる場合は、空白と斜線を置き換える。
    s.replace(['/', ' ', '\t'], "_")
}

fn join(tokens: &[Token]) -> String {
    tokens
        .iter()
        .map(|t| {
            format!(
                "{}/{}/{}/{}/{}",
                field(&t.surface),
                field(&t.pos1),
                field(&t.pos2),
                field(&t.cform),
                field(&t.lemma)
            )
        })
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
            let mut sentence: Vec<Token> = Vec::new();
            for token in morph.tokenize(&doc.body()) {
                let breaks = token.surface.contains('\n');
                let ends = token.surface == "。";
                if !breaks && !ends {
                    if !token.surface.trim().is_empty() {
                        sentence.push(token);
                    }
                    continue;
                }
                if ends && (3..=MAX_TOKENS).contains(&sentence.len()) {
                    writeln!(out, "{}\t{}", path.display(), join(&sentence))?;
                }
                sentence.clear();
            }
        }
    }
    Ok(())
}
