//! 初稿の指摘数と指標の値を数える。生成時の介入の効果を比べるために使う。
//!
//! ```sh
//! cargo run --release --features lindera-unidic --example draft_findings -- docs/content/ja ja
//! ```
//!
//! `suikou check --format text | grep -c ':[0-9]*:[0-9]*:'` では数えられない。
//! 文書指標は位置を持たないため、この検索では常に0件になる。
//! 介入が狙う `ja.mattr100` と `ja.demonstrative_per_1k` はどちらも文書指標である。
//!
//! 局所の指摘は `positions` の件数と `truncated` の和を取る。
//! `Report::MAX_POSITIONS_PER_RULE` が20件で切るため、和を取らないと飽和する。
//!
//! 閾値の範囲内に収まった指標の値も記録する。記録しないと、
//! 閾値をまたがない改善が見えない。
//!
//! 閾値は組み込みの `oss` を直接与える。`.suikou/profile.toml` を読まない。
//! 同ファイルは `ja.mattr100` を 0.60 から 0.64 へ緩めるため、
//! 作業ディレクトリから CLI を実行した場合とは発火率が異なる。
//!
//! プロジェクトの設定をほぼ読まない。`.suikou/register-allow.toml` の許可語も、
//! `[doctype.<型>]` による規則の除外も適用しない。条件を揃えた物差しにするためである。
//! この出力を `suikou check` の結果と同じものとして読んではならない。
//! 設定を適用したこのリポジトリの文書では指摘が出ない場合でも、ここでは出る。
//!
//! 例外が1つある。`glossary::entries()` が作業ディレクトリの `.suikou/glossary.toml` を
//! 読み、同梱の用語集へ重ねる。作業ディレクトリによって `glossary/variant` の件数が変わる。
//! 条件を比べるときは同じ作業ディレクトリから実行する。
//! 拾った場合は出力の冒頭にその旨を表示する。

use std::collections::BTreeMap;
use std::path::Path;
use suikou_core::lang::Lang;
use suikou_core::markdown::Document;
use suikou_core::profile::Profile;
use suikou_core::report::Severity;
use suikou_core::tokenizer::Morphology;

fn med(v: &mut [f64]) -> Option<f64> {
    if v.is_empty() {
        return None;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    Some(v[v.len() / 2])
}

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let dir = args.next().unwrap_or_else(|| {
        eprintln!("使い方: draft_findings <ディレクトリ> <ja|en>");
        std::process::exit(2)
    });
    let lang = match args.next().as_deref() {
        Some("en") => Lang::En,
        _ => Lang::Ja,
    };
    let profile = Profile::builtin("oss").expect("組み込みの oss プロファイル");
    let morph: Box<dyn Morphology> = load(lang)?;

    let mut files: Vec<_> = std::fs::read_dir(Path::new(&dir))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "md"))
        .collect();
    files.sort();

    let mut local_counts: Vec<f64> = Vec::new();
    let mut metric_counts: Vec<f64> = Vec::new();
    // 値が1件も出なかった指標を出力から落とさないため、鍵を先に埋める。
    // 条件を比べるとき、行が無いのと 0 件と書いてあるのは別である。
    // 鍵の集合はプロファイルの閾値から取る。言語の接頭辞で絞る。
    let prefix = match lang {
        Lang::Ja => "ja.",
        Lang::En => "en.",
    };
    let mut values: BTreeMap<String, Vec<f64>> = profile
        .thresholds
        .keys()
        .filter(|k| k.starts_with(prefix))
        .map(|k| (k.clone(), Vec::new()))
        .collect();
    let mut skipped = 0usize;

    if std::path::Path::new(".suikou/glossary.toml").exists() {
        println!("注意: 作業ディレクトリの .suikou/glossary.toml を用語集へ重ねている");
    }
    println!("ファイル\t局所の指摘\t閾値を外れた指標\t地の文あり");
    for path in &files {
        let Ok(src) = std::fs::read_to_string(path) else {
            continue;
        };
        let doc = Document::parse(&src);
        if doc.non_empty_lines < 5 {
            skipped += 1;
            continue;
        }
        let mut report = suikou_core::check::evaluate(&doc, lang, morph.as_ref(), &profile);
        // CLI の analyze と同じ順序で構造の規則を足す。
        report
            .local
            .extend(suikou_core::structure::check_universal(&doc, lang));
        report
            .local
            .extend(suikou_core::structure::check_lead(&doc, lang));

        let local: usize = report
            .local
            .iter()
            .filter(|f| f.severity != Severity::Info)
            .map(|f| f.positions.len() + f.truncated)
            .sum();
        let metrics = report
            .document
            .iter()
            .filter(|m| m.severity != Severity::Info)
            .count();
        for (name, v) in suikou_core::check::measure(&doc, lang, morph.as_ref()) {
            values.entry(name).or_default().push(v);
        }
        local_counts.push(local as f64);
        metric_counts.push(metrics as f64);
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let has_prose = !doc.prose().trim().is_empty();
        println!("{name}\t{local}\t{metrics}\t{has_prose}");
    }

    println!(
        "\n--- 中央値（{} 文書、非空行5行未満の {skipped} 件を除外）",
        local_counts.len()
    );
    match med(&mut local_counts) {
        Some(x) => println!("局所の指摘\t{x}"),
        None => println!("局所の指摘\t対象0件"),
    }
    match med(&mut metric_counts) {
        Some(x) => println!("閾値を外れた指標\t{x}"),
        None => println!("閾値を外れた指標\t対象0件"),
    }
    println!("\n--- 指標の中央値");
    for (name, v) in values.iter_mut() {
        match med(v) {
            Some(x) => println!("{name}\t{x:.4}\t（値が出た {} 件）", v.len()),
            None => println!("{name}\t—\t（値が出た 0 件）"),
        }
    }
    Ok(())
}

#[cfg(feature = "lindera-unidic")]
fn load(lang: Lang) -> anyhow::Result<Box<dyn Morphology>> {
    match lang {
        Lang::Ja => Ok(Box::new(suikou_core::tokenizer::LinderaMorphology::new()?)),
        Lang::En => Ok(Box::new(Unused)),
    }
}

#[cfg(not(feature = "lindera-unidic"))]
fn load(lang: Lang) -> anyhow::Result<Box<dyn Morphology>> {
    match lang {
        Lang::Ja => anyhow::bail!("日本語には --features lindera-unidic が必要"),
        Lang::En => Ok(Box::new(Unused)),
    }
}

/// 英語の経路は形態素解析器を参照しない。参照されたら前提が崩れている。
struct Unused;
impl Morphology for Unused {
    fn tokenize(&self, _text: &str) -> Vec<suikou_core::tokenizer::Token> {
        unreachable!("英語の経路で形態素解析器が呼ばれた")
    }
}
