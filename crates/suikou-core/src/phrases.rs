//! ドキュメントタイプごとの、人間の文書でよく使われる表現。
//!
//! `suikou brief` が、禁止の一覧と並べて「書くべき形」の例として示す。
//! 表現は `corpus/phrases/` の一覧から選んだものである。一覧は、2022-11-30 より前の人間の文書から
//! `research/phrases/extract_ja.py` と `research/phrases/extract_en.py` が取り出す。
//! 選ぶ基準は `data/phrases.toml` の先頭に書いてある。経緯は D-82 にある。

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::lang::Lang;

/// 1つのドキュメントタイプの表現。
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Phrases {
    /// 文末の表現。日本語だけが持つ。
    #[serde(default)]
    pub endings: Vec<String>,
    /// 文頭の表現。
    #[serde(default)]
    pub openings: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct Raw {
    #[serde(default)]
    ja: HashMap<String, Phrases>,
    #[serde(default)]
    en: HashMap<String, Phrases>,
}

fn table() -> &'static Raw {
    static T: OnceLock<Raw> = OnceLock::new();
    T.get_or_init(|| {
        toml::from_str(include_str!("../data/phrases.toml"))
            .expect("同梱の phrases.toml を読めない")
    })
}

/// そのドキュメントタイプの表現。持たないドキュメントタイプでは `None` を返す。
pub fn for_doctype(lang: Lang, doctype: &str) -> Option<&'static Phrases> {
    let t = table();
    match lang {
        Lang::Ja => t.ja.get(doctype),
        Lang::En => t.en.get(doctype),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 計測した一覧の、そのドキュメントタイプと種別の表現。
    fn measured(file: &str, doctype: &str, kind: &str) -> Vec<String> {
        let path = format!("{}/../../corpus/phrases/{file}", env!("CARGO_MANIFEST_DIR"));
        let src = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let mut out = Vec::new();
        for block in src.split("[[phrase]]").skip(1) {
            let field = |name: &str| {
                block
                    .lines()
                    .find_map(|l| l.strip_prefix(&format!("{name} = \"")))
                    .map(|v| v.trim_end_matches('"').to_string())
                    .unwrap_or_default()
            };
            if field("doctype") == doctype && field("kind") == kind {
                out.push(field("text"));
            }
        }
        out
    }

    // 直感で表現を足さない。同梱する表現は、すべて計測した一覧に載っている。
    #[test]
    fn every_bundled_phrase_comes_from_the_measured_list() {
        let t = table();
        for (doctype, p) in &t.ja {
            let tails = measured("ja.toml", doctype, "tail");
            let heads = measured("ja.toml", doctype, "head");
            for e in &p.endings {
                assert!(
                    tails.contains(e),
                    "ja/{doctype}: 文末の表現 {e} が一覧に無い"
                );
            }
            for o in &p.openings {
                assert!(
                    heads.contains(o),
                    "ja/{doctype}: 文頭の表現 {o} が一覧に無い"
                );
            }
        }
        for (doctype, p) in &t.en {
            let heads = measured("en.toml", doctype, "head");
            assert!(
                p.endings.is_empty(),
                "en/{doctype}: 英語は文末の表現を持たない"
            );
            for o in &p.openings {
                assert!(
                    heads.contains(o),
                    "en/{doctype}: 文頭の表現 {o} が一覧に無い"
                );
            }
        }
    }

    #[test]
    fn a_doctype_without_phrases_returns_nothing() {
        assert!(for_doctype(Lang::Ja, "notice").is_none());
        assert!(for_doctype(Lang::Ja, "howto").is_some());
        assert!(for_doctype(Lang::En, "decision").is_some());
    }
}
