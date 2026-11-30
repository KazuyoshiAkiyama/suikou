//! 共起の頻度の下限で不成立を検出できるかを測る。名詞と動詞の共起の調査で使った。
//!
//! ```sh
//! cargo run --release --features lindera-unidic --example colloc_floor -- \
//!     corpus/cache/pro_ja corpus/cache/howto_ja corpus/cache/ai_docs_ja
//! ```
//!
//! 1つめを参照とし、残りを対象として、参照に無い組の割合を出す。
//! 人間の文書でも参照に無い組が多いなら、下限は引き金にならない。

use std::collections::{HashMap, HashSet};
use std::path::Path;
use suikou_core::markdown::Document;
use suikou_core::tokenizer::{LinderaMorphology, Morphology};

/// 意味の希薄な動詞。共起の計測で過剰使用が出た語である。
const LIGHT: [&str; 5] = ["置く", "作る", "取る", "与える", "持つ"];

fn files(dir: &str) -> Vec<std::path::PathBuf> {
    let Ok(entries) = std::fs::read_dir(Path::new(dir)) else {
        return Vec::new();
    };
    let mut out: Vec<_> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "md"))
        .collect();
    out.sort();
    out
}

/// 文書ごとの ⟨名詞, を, 動詞⟩ の組。
fn pairs_per_doc(dir: &str, morph: &dyn Morphology) -> Vec<Vec<(String, String)>> {
    let mut out = Vec::new();
    for path in files(dir) {
        let Ok(src) = std::fs::read_to_string(&path) else {
            continue;
        };
        let doc = Document::parse(&src);
        if doc.non_empty_lines < 5 {
            continue;
        }
        let toks = morph.tokenize(&doc.body());
        let mut found = Vec::new();
        for w in toks.windows(3) {
            if w[0].pos1 != "名詞" || w[1].surface != "を" || w[2].pos1 != "動詞" {
                continue;
            }
            let verb = if w[2].lemma.is_empty() {
                w[2].surface.clone()
            } else {
                w[2].lemma.clone()
            };
            found.push((w[0].surface.clone(), verb));
        }
        out.push(found);
    }
    out
}

fn main() -> anyhow::Result<()> {
    let dirs: Vec<String> = std::env::args().skip(1).collect();
    if dirs.len() < 2 {
        eprintln!("使い方: colloc_floor <参照> <対象>...");
        std::process::exit(2);
    }
    let morph = LinderaMorphology::new()?;
    let reference = pairs_per_doc(&dirs[0], &morph);
    let mut table: HashMap<(String, String), usize> = HashMap::new();
    for doc in &reference {
        for p in doc {
            *table.entry(p.clone()).or_default() += 1;
        }
    }
    // 名詞ごとに、参照で組んでいる漢語動詞（サ変）を集める。
    let mut kango: HashMap<String, HashSet<String>> = HashMap::new();
    for (noun, verb) in table.keys() {
        if verb.ends_with("する") && verb.chars().count() > 2 {
            kango.entry(noun.clone()).or_default().insert(verb.clone());
        }
    }
    println!(
        "参照 {}: 文書 {}、組の種類 {}、総数 {}",
        dirs[0],
        reference.len(),
        table.len(),
        table.values().sum::<usize>()
    );
    println!(
        "\n対象\t文書\t組の総数\t参照に無い\t下限1で発火する文書\t軽動詞かつ参照に無い\t同じ名詞に漢語動詞がある"
    );
    for dir in &dirs {
        let docs = pairs_per_doc(dir, &morph);
        let total: usize = docs.iter().map(|d| d.len()).sum();
        let unseen: usize = docs
            .iter()
            .flatten()
            .filter(|p| !table.contains_key(*p))
            .count();
        let fired = docs
            .iter()
            .filter(|d| d.iter().any(|p| !table.contains_key(p)))
            .count();
        let light_unseen: Vec<&(String, String)> = docs
            .iter()
            .flatten()
            .filter(|p| LIGHT.contains(&p.1.as_str()) && !table.contains_key(*p))
            .collect();
        let with_alt = light_unseen
            .iter()
            .filter(|p| kango.contains_key(&p.0))
            .count();
        println!(
            "{dir}\t{}\t{total}\t{unseen} ({:.1}%)\t{fired} ({:.1}%)\t{}\t{}",
            docs.len(),
            unseen as f64 * 100.0 / total.max(1) as f64,
            fired as f64 * 100.0 / docs.len().max(1) as f64,
            light_unseen.len(),
            with_alt
        );
    }
    Ok(())
}
