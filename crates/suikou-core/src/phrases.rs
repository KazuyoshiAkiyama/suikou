//! 書き方の例。人間の文書でよく使われる文の型と慣用の表現に、役割と例文と効果を添えたものである。
//!
//! `suikou brief` が、禁止の一覧と並べて「書くべき形」の例として示す。一から文を書くときと、
//! 書いた文を手直しするときに使う。
//!
//! 型と表現は、2022-11-30 より前の人間の文書から計測した一覧に載っているものだけを使う。
//! 文の型は `corpus/frames/`、慣用の表現は `corpus/phrases/` にある。役割と例文と効果は、
//! 計測ではなく著者が書いた説明である。選ぶ基準は `data/phrases.toml` の先頭に、経緯は D-85 にある。

use std::sync::OnceLock;

use serde::Deserialize;

use crate::lang::Lang;

/// どのドキュメントタイプにも示す例が `doctypes` に持つ名前。
pub const COMMON: &str = "common";

/// 1つの書き方の例。
#[derive(Debug, Clone, Deserialize)]
pub struct Sample {
    /// その文が果たす役割。
    pub function: String,
    /// 文の型か、慣用の表現。具体的な語句は `〜`（英語は `…`）で表す。
    pub text: String,
    /// 型を使った例文。コーパスの文ではなく、この例のために書いた文である。
    pub example: String,
    /// その書き方が読者にもたらす効果。見出しとタイトルの例は持たない。
    #[serde(default)]
    pub effect: String,
    /// 示すドキュメントタイプ。`common` は、どのドキュメントタイプにも示す。
    pub doctypes: Vec<String>,
    /// 根拠となる計測の項目。`種別:文字列` の形で、種別は `corpus/frames/` の
    /// `sentence`、`link`、`end` か、`corpus/phrases/` の `tail`、`head` である。
    /// 見出しとタイトルの例では、`corpus/headings/` の `heading`、`title` と、その末尾と先頭の形である。
    pub measured: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct Raw {
    /// 例を示さないドキュメントタイプ。
    #[serde(default)]
    skip: Vec<String>,
    #[serde(default)]
    ja: Vec<Sample>,
    #[serde(default)]
    en: Vec<Sample>,
    /// 見出しとタイトルの例。
    #[serde(default)]
    ja_heading: Vec<Sample>,
    #[serde(default)]
    en_heading: Vec<Sample>,
}

fn table() -> &'static Raw {
    static T: OnceLock<Raw> = OnceLock::new();
    T.get_or_init(|| {
        toml::from_str(include_str!("../data/phrases.toml"))
            .expect("同梱の phrases.toml を読めない")
    })
}

/// そのドキュメントタイプに示す例。そのドキュメントタイプに固有の例を先に、共通の例を後に返す。
pub fn for_doctype(lang: Lang, doctype: &str) -> Vec<&'static Sample> {
    let t = table();
    select(
        match lang {
            Lang::Ja => &t.ja,
            Lang::En => &t.en,
        },
        doctype,
    )
}

/// そのドキュメントタイプに示す、見出しとタイトルの例。並べる順序は `for_doctype` と同じである。
pub fn headings_for_doctype(lang: Lang, doctype: &str) -> Vec<&'static Sample> {
    let t = table();
    select(
        match lang {
            Lang::Ja => &t.ja_heading,
            Lang::En => &t.en_heading,
        },
        doctype,
    )
}

fn select(all: &'static [Sample], doctype: &str) -> Vec<&'static Sample> {
    if table().skip.iter().any(|s| s == doctype) {
        return Vec::new();
    }
    let has = |s: &Sample, name: &str| s.doctypes.iter().any(|d| d == name);
    let own = all.iter().filter(|s| has(s, doctype));
    let common = all.iter().filter(|s| !has(s, doctype) && has(s, COMMON));
    own.chain(common).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// 共通の例は、計測したコーパスのうち、これ以上の数で使われている型に限る。
    const COMMON_MIN: usize = 4;

    /// 計測した一覧。`種別:文字列` から、その項目が計測されたドキュメントタイプの名前を引く。
    fn measured(lang: &str) -> HashMap<String, Vec<String>> {
        let mut out = HashMap::new();
        for (dir, mark) in [
            ("frames", "[[frame]]"),
            ("phrases", "[[phrase]]"),
            ("headings", "[[heading]]"),
        ] {
            let path = format!(
                "{}/../../corpus/{dir}/{lang}.toml",
                env!("CARGO_MANIFEST_DIR")
            );
            let src = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
            for block in src.split(mark).skip(1) {
                let field = |name: &str| {
                    block
                        .lines()
                        .find_map(|l| l.strip_prefix(&format!("{name} = \"")))
                        .map(|v| v.trim_end_matches('"').to_string())
                        .unwrap_or_default()
                };
                let types: Vec<String> = block
                    .lines()
                    .filter_map(|l| l.strip_prefix("share."))
                    .filter_map(|l| l.split(' ').next())
                    .map(str::to_string)
                    .collect();
                out.insert(format!("{}:{}", field("kind"), field("text")), types);
            }
        }
        out
    }

    // 直感で型を足さない。同梱する例の型と表現は、すべて計測した一覧に載っており、
    // 示すドキュメントタイプのコーパスで使われている。
    #[test]
    fn every_bundled_sample_rests_on_a_measured_item() {
        let t = table();
        for (lang, samples) in [("ja", &t.ja), ("en", &t.en)] {
            let list = measured(lang);
            for s in samples {
                assert!(
                    !s.measured.is_empty(),
                    "{lang}/{}: 計測の項目が無い",
                    s.text
                );
                assert!(
                    !s.doctypes.is_empty(),
                    "{lang}/{}: ドキュメントタイプが無い",
                    s.text
                );
                for key in &s.measured {
                    let types = list
                        .get(key)
                        .unwrap_or_else(|| panic!("{lang}/{}: {key} が計測した一覧に無い", s.text));
                    for d in &s.doctypes {
                        if d == COMMON {
                            assert!(
                                types.len() >= COMMON_MIN,
                                "{lang}/{}: {key} は {} 個のコーパスでしか計測されていない",
                                s.text,
                                types.len()
                            );
                        } else {
                            assert!(
                                types.contains(d),
                                "{lang}/{}: {key} は {d} のコーパスで計測されていない",
                                s.text
                            );
                        }
                    }
                }
            }
        }
    }

    // 慣用の表現は、例文がその表現を実際に使っている。
    #[test]
    fn an_example_uses_the_idiom_it_illustrates() {
        let t = table();
        for (lang, samples) in [("ja", &t.ja), ("en", &t.en)] {
            for s in samples {
                for key in &s.measured {
                    let Some((kind, text)) = key.split_once(':') else {
                        panic!("{lang}/{}: {key} の形が違う", s.text);
                    };
                    if kind == "tail" || kind == "head" {
                        assert!(
                            s.example.to_lowercase().contains(&text.to_lowercase()),
                            "{lang}/{}: 例文が {text} を使っていない",
                            s.text
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_samples_of_a_doctype_come_before_the_common_ones() {
        let list = for_doctype(Lang::Ja, "readme");
        let first_common = list
            .iter()
            .position(|s| !s.doctypes.iter().any(|d| d == "readme"))
            .expect("共通の例がある");
        assert!(first_common > 0, "README に固有の例がある");
        assert!(list[first_common..]
            .iter()
            .all(|s| !s.doctypes.iter().any(|d| d == "readme")));
    }

    // 見出しとタイトルの例も、計測した一覧に載っており、示すドキュメントタイプのコーパスで使われている。
    #[test]
    fn every_bundled_heading_rests_on_a_measured_item() {
        let t = table();
        for (lang, samples) in [("ja", &t.ja_heading), ("en", &t.en_heading)] {
            let list = measured(lang);
            assert!(!samples.is_empty(), "{lang}: 見出しの例が無い");
            for s in samples {
                assert!(
                    !s.measured.is_empty() && !s.doctypes.is_empty(),
                    "{lang}/{}",
                    s.text
                );
                for key in &s.measured {
                    assert!(
                        key.starts_with("heading") || key.starts_with("title"),
                        "{lang}/{}: {key} は見出しの計測ではない",
                        s.text
                    );
                    let types = list
                        .get(key)
                        .unwrap_or_else(|| panic!("{lang}/{}: {key} が計測した一覧に無い", s.text));
                    for d in &s.doctypes {
                        if d == COMMON {
                            assert!(types.len() >= COMMON_MIN, "{lang}/{}: {key}", s.text);
                        } else {
                            assert!(
                                types.contains(d),
                                "{lang}/{}: {key} は {d} のコーパスで計測されていない",
                                s.text
                            );
                        }
                    }
                }
            }
        }
    }

    // 見出しの例は、計測した形をそのまま持つ。末尾の形は例の末尾に、先頭の形は例の先頭にある。
    #[test]
    fn a_heading_example_has_the_form_it_illustrates() {
        let t = table();
        for (lang, samples) in [("ja", &t.ja_heading), ("en", &t.en_heading)] {
            for s in samples {
                let example = s.example.to_lowercase();
                for key in &s.measured {
                    let (kind, text) = key.split_once(':').expect("種別:文字列");
                    let fixed = text
                        .trim_matches(|c| c == '〜' || c == '…' || c == ' ')
                        .to_lowercase();
                    let ok = if kind.ends_with("_tail") {
                        example.ends_with(&fixed) && example != fixed
                    } else if kind.ends_with("_head") {
                        example.starts_with(&fixed) && example != fixed
                    } else {
                        example == fixed
                    };
                    assert!(
                        ok,
                        "{lang}/{}: 例「{}」が {key} の形ではない",
                        s.text, s.example
                    );
                }
            }
        }
    }

    #[test]
    fn the_headings_of_a_doctype_come_before_the_common_ones() {
        let list = headings_for_doctype(Lang::Ja, "howto");
        assert!(list[0].doctypes.iter().any(|d| d == "howto"));
        assert!(headings_for_doctype(Lang::Ja, "notice").is_empty());
        assert!(!headings_for_doctype(Lang::En, "design").is_empty());
    }

    // 文の例は、効果の説明を必ず持つ。見出しの例は持たなくてよい。
    #[test]
    fn every_sentence_sample_states_its_effect() {
        let t = table();
        for s in t.ja.iter().chain(&t.en) {
            assert!(!s.effect.is_empty(), "{}: 効果が無い", s.text);
        }
    }

    #[test]
    fn a_skipped_doctype_has_no_samples() {
        assert!(for_doctype(Lang::Ja, "notice").is_empty());
        assert!(!for_doctype(Lang::Ja, "decision").is_empty());
        assert!(!for_doctype(Lang::En, "howto").is_empty());
    }
}
