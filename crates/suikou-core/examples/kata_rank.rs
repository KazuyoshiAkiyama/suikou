//! `register/prefer-katakana` の対応表のうち、どの組が実際に発火するかを数える。
//!
//! ```sh
//! cargo run --release --features lindera-unidic --example kata_rank -- \
//!     corpus/cache/pro_ja corpus/cache/ai_docs_ja
//! ```
//!
//! 2つのディレクトリを渡すと、組ごとに文書率の差を出す。
//! 先に人間のコーパス、後に AI のコーパスを置く。
//! 差の大きい組は生成前の指示へ渡す候補である。経緯は D-54 にある。
//!
//! 対応表は53組あり、全部を指示に書くと出力が膨らむ。
//! 発火しない組を落とすために測る。差が負の組は、その漢語が人間の文書で
//! 普通に使われていることを示すため、対応表の側の見直しの候補になる。
//!
//! 許可語は適用しない。`.suikou/register-allow.toml` を読まないため、
//! このリポジトリで打ち消してある組もここでは数える。

use std::collections::{HashMap, HashSet};
use std::path::Path;
use suikou_core::markdown::Document;
use suikou_core::tokenizer::Morphology;

/// 組ごとの出現数と、その組が出た文書数。
#[derive(Default, Clone, Copy)]
struct Hits {
    occurrences: usize,
    docs: usize,
}

/// コーパス1件の集計。
struct Tally {
    dir: String,
    docs: usize,
    hit_docs: usize,
    per_pair: HashMap<String, Hits>,
}

fn scan(dir: &str, morph: &dyn Morphology) -> anyhow::Result<Tally> {
    let pairs = suikou_core::register::katakana_pairs();
    let allow: HashSet<String> = HashSet::new();
    let mut t = Tally {
        dir: dir.to_string(),
        docs: 0,
        hit_docs: 0,
        per_pair: HashMap::new(),
    };
    let mut files: Vec<_> = std::fs::read_dir(Path::new(dir))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "md"))
        .collect();
    files.sort();
    for path in &files {
        let Ok(src) = std::fs::read_to_string(path) else {
            continue;
        };
        let doc = Document::parse(&src);
        if doc.non_empty_lines < 5 {
            continue;
        }
        t.docs += 1;
        let Some(f) = suikou_core::register::check_katakana(&doc, morph, pairs, &allow) else {
            continue;
        };
        t.hit_docs += 1;
        // 指摘は `漢語→カタカナ語｜前後の文` の形で位置に入る。
        let mut seen: HashSet<String> = HashSet::new();
        for p in &f.positions {
            let pair = p.text.split('｜').next().unwrap_or_default().to_string();
            let e = t.per_pair.entry(pair.clone()).or_default();
            e.occurrences += 1;
            if seen.insert(pair) {
                e.docs += 1;
            }
        }
    }
    Ok(t)
}

fn doc_rate(h: Hits, docs: usize) -> f64 {
    h.docs as f64 * 100.0 / docs.max(1) as f64
}

fn main() -> anyhow::Result<()> {
    let morph = suikou_core::tokenizer::LinderaMorphology::new()?;
    let dirs: Vec<String> = std::env::args().skip(1).collect();
    if dirs.is_empty() {
        eprintln!("使い方: kata_rank <人間のディレクトリ> [AI のディレクトリ]");
        std::process::exit(2);
    }
    let mut tallies = Vec::new();
    for d in &dirs {
        let t = scan(d, &morph)?;
        println!(
            "{}\t{}文書\t発火 {}文書 {:.1}%",
            t.dir,
            t.docs,
            t.hit_docs,
            t.hit_docs as f64 * 100.0 / t.docs.max(1) as f64
        );
        tallies.push(t);
    }
    let [human, ai] = &tallies[..] else {
        return Ok(());
    };
    let mut pairs: Vec<&String> = human.per_pair.keys().chain(ai.per_pair.keys()).collect();
    pairs.sort();
    pairs.dedup();
    let mut rows: Vec<(f64, &str, f64, f64, usize, usize)> = Vec::new();
    for pair in pairs {
        let h = human.per_pair.get(pair).copied().unwrap_or_default();
        let a = ai.per_pair.get(pair).copied().unwrap_or_default();
        let (hr, ar) = (doc_rate(h, human.docs), doc_rate(a, ai.docs));
        rows.push((ar - hr, pair, hr, ar, h.occurrences, a.occurrences));
    }
    rows.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    println!("\n組\t人間の文書率\tAI の文書率\t差\t人間の件数\tAI の件数");
    for (diff, pair, hr, ar, hc, ac) in &rows {
        println!("{pair}\t{hr:.1}%\t{ar:.1}%\t{diff:+.1}\t{hc}\t{ac}");
    }
    Ok(())
}
