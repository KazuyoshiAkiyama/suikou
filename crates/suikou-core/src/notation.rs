use std::collections::BTreeMap;

use crate::markdown::Document;
use crate::register::{seek, tokenize_body_blocks};
use crate::report::{LocalFinding, Position, Report, Severity};
use crate::tokenizer::Morphology;

pub const RULE_INCONSISTENT_NOTATION: &str = "maint/inconsistent-notation";

const SHORTEST_KANJI_SPELLING: usize = 2;

fn is_katakana(c: char) -> bool {
    ('ァ'..='ヶ').contains(&c) || c == 'ー'
}

fn is_hiragana(c: char) -> bool {
    ('ぁ'..='ん').contains(&c)
}

fn is_kanji(c: char) -> bool {
    ('一'..='鿿').contains(&c) || c == '々'
}

fn spelling_independent_key(noun: &str) -> Option<String> {
    if noun.chars().all(is_katakana) {
        let without_final_long_vowel_mark = noun.strip_suffix('ー').unwrap_or(noun);
        return (without_final_long_vowel_mark.chars().count() >= 2)
            .then(|| without_final_long_vowel_mark.to_string());
    }
    if noun.chars().all(|c| is_kanji(c) || is_hiragana(c)) {
        let without_okurigana: String = noun.chars().filter(|c| is_kanji(*c)).collect();
        return (without_okurigana.chars().count() >= SHORTEST_KANJI_SPELLING)
            .then_some(without_okurigana);
    }
    None
}

fn is_subsequence(shorter: &str, longer: &str) -> bool {
    let mut rest = longer.chars();
    shorter.chars().all(|c| rest.any(|l| l == c))
}

fn one_drops_characters_of_the_other(a: &str, b: &str) -> bool {
    is_subsequence(a, b) || is_subsequence(b, a)
}

struct Occurrence {
    goshu: &'static str,
    spelling: String,
    position: Position,
}

pub fn check(doc: &Document, morph: &dyn Morphology) -> Option<LocalFinding> {
    let mut occurrences_by_key: BTreeMap<String, Vec<Occurrence>> = BTreeMap::new();
    for (block, tokens) in tokenize_body_blocks(doc, morph) {
        let mut cursor = 0usize;
        for token in &tokens {
            let at = seek(&block.text, cursor, &token.surface);
            cursor = (at + token.surface.len()).min(block.text.len());
            if token.pos1 != "名詞" {
                continue;
            }
            let Some(key) = spelling_independent_key(&token.surface) else {
                continue;
            };
            let length = token.surface.chars().count();
            let excerpt = crate::rules::context_at(&block.text, at, length, crate::lang::Lang::Ja);
            occurrences_by_key.entry(key).or_default().push(Occurrence {
                goshu: token.goshu,
                spelling: token.surface.clone(),
                position: Position {
                    line: block.line,
                    column: block.text[..at].chars().count() + 1,
                    text: excerpt,
                },
            });
        }
    }

    let mut positions = Vec::new();
    for occurrences in occurrences_by_key.into_values() {
        let mut count_by_spelling: BTreeMap<&str, usize> = BTreeMap::new();
        for occurrence in &occurrences {
            *count_by_spelling.entry(&occurrence.spelling).or_default() += 1;
        }
        if count_by_spelling.len() < 2 {
            continue;
        }
        let dominant = count_by_spelling
            .iter()
            .max_by_key(|(spelling, count)| (**count, spelling.chars().count()))
            .map(|(spelling, _)| spelling.to_string())
            .expect("表記が2つ以上ある");
        let goshu_of_dominant = occurrences
            .iter()
            .find(|o| o.spelling == dominant)
            .map(|o| o.goshu)
            .expect("多い方の表記の出現");
        for occurrence in occurrences {
            if occurrence.spelling != dominant
                && occurrence.goshu == goshu_of_dominant
                && one_drops_characters_of_the_other(&occurrence.spelling, &dominant)
            {
                positions.push(Position {
                    text: format!(
                        "{}→{}｜{}",
                        occurrence.spelling, dominant, occurrence.position.text
                    ),
                    ..occurrence.position
                });
            }
        }
    }
    if positions.is_empty() {
        return None;
    }
    positions.sort_by_key(|p| (p.line, p.column));
    let total = positions.len();
    positions.truncate(Report::MAX_POSITIONS_PER_RULE);
    Some(LocalFinding {
        rule_id: RULE_INCONSISTENT_NOTATION.to_string(),
        severity: Severity::Warning,
        message: "同じ単語の表記が文書の中で混在している。多い方の表記に統一する".to_string(),
        truncated: total - positions.len(),
        positions,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokenizer::FakeMorphology;

    fn morph() -> FakeMorphology {
        FakeMorphology::from_spec(
            "サーバー|名詞|普通名詞||外 サーバ|名詞|普通名詞||外 を|助詞|格助詞||和 \
             の|助詞|格助詞||和 。|補助記号|句点|| 起動|名詞|普通名詞||漢 \
             する|動詞|非自立可能|終止形-一般|和 割り当て|名詞|普通名詞||和 \
             割当|名詞|普通名詞||和 時|名詞|普通名詞||和 とき|名詞|普通名詞||和",
        )
    }

    fn found(text: &str) -> Vec<String> {
        check(&Document::parse(text), &morph())
            .map(|f| f.positions.into_iter().map(|p| p.text).collect())
            .unwrap_or_default()
    }

    #[test]
    fn a_katakana_word_with_and_without_the_long_vowel_mark_is_reported_at_the_rarer_spelling() {
        let texts = found("サーバーを起動する。サーバーを起動する。\n\nサーバを起動する。\n");
        assert_eq!(texts.len(), 1);
        assert!(texts[0].starts_with("サーバ→サーバー｜"), "{texts:?}");
    }

    #[test]
    fn a_noun_with_and_without_okurigana_is_reported() {
        let texts = found("割り当てを起動する。割り当てを起動する。割当を起動する。\n");
        assert_eq!(texts.len(), 1);
        assert!(texts[0].starts_with("割当→割り当て｜"), "{texts:?}");
    }

    #[test]
    fn a_long_vowel_mark_inside_the_word_makes_a_different_word() {
        let m = FakeMorphology::from_spec(
            "パス|名詞|普通名詞||外 パース|名詞|普通名詞||外 の|助詞|格助詞||和 。|補助記号|句点||",
        );
        let d = Document::parse("パスのパース。パスのパース。パスのパス。\n");
        assert!(check(&d, &m).is_none());
    }

    #[test]
    fn a_kango_and_a_wago_that_share_their_kanji_are_different_words() {
        let m = FakeMorphology::from_spec(
            "置換|名詞|普通名詞||漢 置き換え|名詞|普通名詞||和 の|助詞|格助詞||和 。|補助記号|句点||",
        );
        let d = Document::parse("置換の置き換え。置換の置換。\n");
        assert!(check(&d, &m).is_none());
    }

    #[test]
    fn nouns_that_differ_by_more_than_dropped_okurigana_are_different_words() {
        let m = FakeMorphology::from_spec(
            "入れ替え|名詞|普通名詞||和 入れ替わり|名詞|普通名詞||和 の|助詞|格助詞||和 。|補助記号|句点||",
        );
        let d = Document::parse("入れ替えの入れ替わり。入れ替えの入れ替え。\n");
        assert!(check(&d, &m).is_none());
    }

    #[test]
    fn a_word_written_one_way_is_not_reported() {
        assert!(found("サーバーを起動する。サーバーを起動する。\n").is_empty());
    }

    #[test]
    fn nouns_with_fewer_than_two_kanji_are_not_compared() {
        let m = FakeMorphology::from_spec(
            "時|名詞|普通名詞||和 とき|名詞|普通名詞||和 話|名詞|普通名詞||和 話し|名詞|普通名詞||和 \
             こと|名詞|普通名詞||和 ことば|名詞|普通名詞||和 の|助詞|格助詞||和 。|補助記号|句点||",
        );
        for src in ["時のとき。\n", "話の話し。\n", "ことのことば。\n"] {
            assert!(check(&Document::parse(src), &m).is_none(), "{src}");
        }
    }
}
