//! 文頭の接続表現と、文中の関係を示す語を数える。
//!
//! ```sh
//! cargo run --release --example discourse -- corpus/cache/pro_ja corpus/cache/ai_docs_ja
//! ```
//!
//! 形態素解析器を使わない。文字列の一致で数える。
//! 接続表現は複数の形態素に割れるものがあり、品詞では揃わない。
//! 「そのため」は連体詞と名詞、「一方」は名詞、「したがって」は接続詞である。
//!
//! 地の文だけを対象とする。箇条書きの項目には文頭の接続表現が現れにくく、
//! 混ぜると箇条書きの多い文書の値が下がる。

use std::path::Path;
use suikou_core::markdown::{split_sentences_ja, Document};

/// 文頭に現れる接続表現。
const HEADS: [&str; 26] = [
    "また",
    "さらに",
    "そして",
    "しかし",
    "ただし",
    "一方",
    "したがって",
    "そのため",
    "このため",
    "これにより",
    "つまり",
    "すなわち",
    "具体的には",
    "例えば",
    "たとえば",
    "なお",
    "そこで",
    "まず",
    "次に",
    "最後に",
    "加えて",
    "逆に",
    "なぜなら",
    "その結果",
    "よって",
    "ここで",
];

/// 文中に現れる関係を示す語。意図の型ごとに並べる。
const MARKERS: [(&str, &str); 10] = [
    ("条件", "場合"),
    ("条件", "ときは"),
    ("条件", "すると"),
    ("理由", "ためである"),
    ("理由", "からである"),
    ("目的", "ために"),
    ("手段", "によって"),
    ("手段", "により"),
    ("逆接", "ただし"),
    ("対比", "一方"),
];

struct Tally {
    name: String,
    docs: usize,
    sentences: usize,
    heads: Vec<usize>,
    markers: Vec<usize>,
    /// 文頭が接続表現である文の数。
    with_head: usize,
    /// 段落の先頭の文の数。段落の2文目以降の数。
    first: usize,
    later: usize,
    /// そのうち文頭が接続表現であるもの。
    first_head: usize,
    later_head: usize,
    /// 文ごとの字数。空白を除いて数える。
    lengths: Vec<usize>,
    /// 文書ごとの、段落の2文目以降で関係を示す語を持つ文の割合。
    /// 2文目以降が1文も無い文書は数えない。
    doc_rates: Vec<f64>,
}

fn scan(dir: &str) -> std::io::Result<Tally> {
    let mut t = Tally {
        name: Path::new(dir)
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned(),
        docs: 0,
        sentences: 0,
        heads: vec![0; HEADS.len()],
        markers: vec![0; MARKERS.len()],
        with_head: 0,
        first: 0,
        later: 0,
        first_head: 0,
        later_head: 0,
        lengths: Vec::new(),
        doc_rates: Vec::new(),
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
        let (before_later, before_head) = (t.later, t.later_head);
        // 段落は地の文の1行に対応する。行ごとに文へ割って位置を見る。
        for line in doc.prose().lines() {
            for (idx, s) in split_sentences_ja(line).iter().enumerate() {
                t.sentences += 1;
                t.lengths
                    .push(s.chars().filter(|c| !c.is_whitespace()).count());
                let head = s.trim();
                let mut hit = false;
                for (i, h) in HEADS.iter().enumerate() {
                    if head.starts_with(h) {
                        t.heads[i] += 1;
                        hit = true;
                        break;
                    }
                }
                if hit {
                    t.with_head += 1;
                }
                if idx == 0 {
                    t.first += 1;
                    if hit {
                        t.first_head += 1;
                    }
                } else {
                    t.later += 1;
                    if hit {
                        t.later_head += 1;
                    }
                }
                for (i, (_, m)) in MARKERS.iter().enumerate() {
                    t.markers[i] += head.matches(m).count();
                }
            }
        }
        let later = t.later - before_later;
        if later > 0 {
            t.doc_rates
                .push((t.later_head - before_head) as f64 * 100.0 / later as f64);
        }
    }
    Ok(t)
}

fn per100(n: usize, sentences: usize) -> f64 {
    n as f64 * 100.0 / sentences.max(1) as f64
}

fn main() -> std::io::Result<()> {
    let dirs: Vec<String> = std::env::args().skip(1).collect();
    if dirs.is_empty() {
        eprintln!("使い方: discourse <ディレクトリ> [<ディレクトリ> ...]");
        std::process::exit(2);
    }
    let tallies: Vec<Tally> = dirs.iter().map(|d| scan(d)).collect::<Result<_, _>>()?;
    print!("項目");
    for t in &tallies {
        print!("\t{}", t.name);
    }
    println!();
    print!("文書");
    for t in &tallies {
        print!("\t{}", t.docs);
    }
    println!();
    print!("文");
    for t in &tallies {
        print!("\t{}", t.sentences);
    }
    println!();
    print!("文頭が接続表現の割合");
    for t in &tallies {
        print!("\t{:.1}%", per100(t.with_head, t.sentences));
    }
    print!("\n段落の先頭の文で接続表現");
    for t in &tallies {
        print!("\t{:.1}%", per100(t.first_head, t.first));
    }
    print!("\n段落の2文目以降で接続表現");
    for t in &tallies {
        print!("\t{:.1}%", per100(t.later_head, t.later));
    }
    print!("\n文書単位の割合の5%分位");
    for t in &tallies {
        let mut v = t.doc_rates.clone();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let q = if v.is_empty() { 0.0 } else { v[v.len() / 20] };
        print!("\t{q:.1}%");
    }
    print!("\n文書単位の割合の中央");
    for t in &tallies {
        let mut v = t.doc_rates.clone();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let q = if v.is_empty() { 0.0 } else { v[v.len() / 2] };
        print!("\t{q:.1}%");
    }
    for bound in [1.0, 3.0, 5.0, 8.0, 10.0] {
        print!("\n{bound:.0}% 未満の文書");
        for t in &tallies {
            let n = t.doc_rates.iter().filter(|x| **x < bound).count();
            print!(
                "\t{:.1}%",
                n as f64 * 100.0 / t.doc_rates.len().max(1) as f64
            );
        }
    }
    print!("\n一文の字数の中央値");
    for t in &tallies {
        let mut v = t.lengths.clone();
        v.sort_unstable();
        let m = if v.is_empty() { 0 } else { v[v.len() / 2] };
        print!("\t{m}");
    }
    print!("\n一文の字数の90%分位");
    for t in &tallies {
        let mut v = t.lengths.clone();
        v.sort_unstable();
        let m = if v.is_empty() {
            0
        } else {
            v[(v.len() * 9 / 10).min(v.len() - 1)]
        };
        print!("\t{m}");
    }
    print!("\n段落あたりの文数");
    for t in &tallies {
        print!("\t{:.2}", t.sentences as f64 / t.first.max(1) as f64);
    }
    println!("\n\n--- 文頭の接続表現（100文あたり）");
    for (i, h) in HEADS.iter().enumerate() {
        print!("{h}");
        for t in &tallies {
            print!("\t{:.2}", per100(t.heads[i], t.sentences));
        }
        println!();
    }
    println!("\n--- 関係を示す語（100文あたり）");
    for (i, (kind, m)) in MARKERS.iter().enumerate() {
        print!("{kind}: {m}");
        for t in &tallies {
            print!("\t{:.2}", per100(t.markers[i], t.sentences));
        }
        println!();
    }
    Ok(())
}
