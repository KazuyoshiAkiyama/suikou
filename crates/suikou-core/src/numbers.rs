use std::collections::BTreeMap;
use std::sync::OnceLock;

use regex::Regex;

use crate::lang::Lang;
use crate::markdown::{BlockKind, Document};
use crate::report::{LocalFinding, Position, Report, Severity};

pub const RULE_NUMBERS_IN_SENTENCE: &str = "structure/numbers-in-sentence";

const MIN_SAME_UNIT: usize = 3;

fn quantity_pattern(lang: Lang) -> &'static Regex {
    static JA: OnceLock<Regex> = OnceLock::new();
    static EN: OnceLock<Regex> = OnceLock::new();
    match lang {
        Lang::Ja => JA.get_or_init(|| {
            Regex::new(
                r"\d[\d,]*(?:\.\d+)?\s*(%|％|件|回|個|ミリ秒|秒|分|時間|日間|か月|ヶ月|週間|倍|行|語|文字|字|人|台|本|点|ms|KB|MB|GB|TB|MiB|GiB|TPS|QPS|円|ドル|バイト|ビット|トークン)",
            )
            .unwrap()
        }),
        Lang::En => EN.get_or_init(|| {
            Regex::new(
                r"\d[\d,]*(?:\.\d+)?[ -]?(%|(?:percent|ms|seconds?|minutes?|hours?|days?|weeks?|months?|KB|MB|GB|TB|KiB|MiB|GiB|bytes?|bits?|times|requests|users|lines|words|files|documents|tokens|nodes|items|rows)\b)",
            )
            .unwrap()
        }),
    }
}

fn link_target() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"https?://\S+").unwrap())
}

fn continues_a_token(before: Option<char>) -> bool {
    before.is_some_and(|c| c.is_alphanumeric() || matches!(c, '.' | '#' | '-' | '_' | '%'))
}

fn unit_key(unit: &str) -> String {
    let lower = unit.to_ascii_lowercase();
    match lower.as_str() {
        "％" => "%".to_string(),
        "ms" | "times" => lower,
        _ if unit.is_ascii() && lower.len() > 3 && lower.ends_with('s') => {
            lower[..lower.len() - 1].to_string()
        }
        _ if unit.is_ascii() && unit.len() <= 3 => unit.to_string(),
        _ => lower,
    }
}

fn sentence_spans(text: &str, lang: Lang) -> Vec<(usize, usize)> {
    let mut spans = Vec::new();
    let mut from = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        let ends = match lang {
            Lang::Ja => matches!(c, '。' | '！' | '？'),
            Lang::En => {
                matches!(c, '.' | '!' | '?')
                    && chars.peek().is_none_or(|(_, next)| next.is_whitespace())
            }
        };
        if ends {
            let to = i + c.len_utf8();
            spans.push((from, to));
            from = to;
        }
    }
    if from < text.len() {
        spans.push((from, text.len()));
    }
    spans
}

/// 文の中で、同じ単位の数値が最初に現れる位置と長さ。`MIN_SAME_UNIT` 個に満たない文では `None`。
fn crowded_unit(sentence: &str, lang: Lang) -> Option<(usize, usize)> {
    let mut by_unit: BTreeMap<String, Vec<(usize, usize)>> = BTreeMap::new();
    for found in quantity_pattern(lang).captures_iter(sentence) {
        let whole = found.get(0).unwrap();
        if continues_a_token(sentence[..whole.start()].chars().next_back()) {
            continue;
        }
        by_unit
            .entry(unit_key(&found[1]))
            .or_default()
            .push((whole.start(), whole.as_str().chars().count()));
    }
    by_unit
        .into_values()
        .filter(|at| at.len() >= MIN_SAME_UNIT)
        .map(|at| at[0])
        .min()
}

pub fn check(doc: &Document, lang: Lang) -> Vec<LocalFinding> {
    let mut positions = Vec::new();
    for block in &doc.blocks {
        if !matches!(block.kind, BlockKind::Prose | BlockKind::ListItem) {
            continue;
        }
        let text = link_target().replace_all(&block.text, |m: &regex::Captures<'_>| {
            " ".repeat(m[0].len())
        });
        for (from, to) in sentence_spans(&text, lang) {
            if let Some((at, len)) = crowded_unit(&text[from..to], lang) {
                positions.push(Position {
                    line: block.line,
                    column: block.text[..from + at].chars().count() + 1,
                    text: crate::rules::excerpt_at(&block.text, from + at, len, lang),
                });
            }
        }
    }
    if positions.is_empty() {
        return Vec::new();
    }
    let total = positions.len();
    positions.truncate(Report::MAX_POSITIONS_PER_RULE);
    vec![LocalFinding {
        rule_id: RULE_NUMBERS_IN_SENTENCE.to_string(),
        severity: Severity::Info,
        message: "1つの文に同じ単位の数値が3個以上ある。読者に覚えてほしい値だけを文に残して、ほかの値は表に移す".to_string(),
        truncated: total - positions.len(),
        positions,
    }]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reported(src: &str, lang: Lang) -> Vec<Position> {
        check(&Document::parse(src), lang)
            .into_iter()
            .flat_map(|f| f.positions)
            .collect()
    }

    #[test]
    fn three_values_of_one_unit_in_a_sentence_are_reported_at_the_first_value() {
        let found = reported(
            "発火率は、教材で 22.9%、製品の文書で 33.1%、AI の文書で 78.0% である。\n",
            Lang::Ja,
        );
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].line, found[0].column), (1, 10));
    }

    #[test]
    fn two_values_of_one_unit_are_not_reported() {
        assert!(reported("発火率は 22.9% から 8.5% に低下した。\n", Lang::Ja).is_empty());
    }

    #[test]
    fn values_of_different_units_are_not_counted_together() {
        assert!(reported(
            "再確認は 2 分後に最大 10 回行い、遅延は 5 秒、閾値は 60% である。\n",
            Lang::Ja
        )
        .is_empty());
    }

    #[test]
    fn values_in_separate_sentences_are_not_counted_together() {
        assert!(reported(
            "教材では 22.9% である。製品の文書では 33.1% である。AI の文書では 78.0% である。\n",
            Lang::Ja
        )
        .is_empty());
    }

    #[test]
    fn full_width_and_half_width_percent_signs_are_one_unit() {
        assert_eq!(
            reported("内訳は 10%、20％、70% である。\n", Lang::Ja).len(),
            1
        );
    }

    #[test]
    fn a_list_item_is_checked() {
        assert_eq!(
            reported("- 実測は 147ms、207ms、258ms であった。\n", Lang::Ja).len(),
            1
        );
    }

    #[test]
    fn tables_and_headings_are_not_checked() {
        assert!(reported(
            "# 10% と 20% と 30%\n\n| a | b | c |\n|---|---|---|\n| 10% | 20% | 30% |\n",
            Lang::Ja
        )
        .is_empty());
    }

    #[test]
    fn percent_encoded_urls_are_not_values() {
        assert!(reported(
            "詳細は https://example.com/a%E3%81%82%E3%81%84%E3%81%86 にある 10% の例を参照する。\n",
            Lang::Ja
        )
        .is_empty());
    }

    #[test]
    fn digits_inside_an_identifier_are_not_values() {
        assert!(reported(
            "v1.2件 と abc3件 と x-4件 を除く 5件 だけを数える。\n",
            Lang::Ja
        )
        .is_empty());
    }

    #[test]
    fn english_plural_and_singular_units_are_one_unit() {
        let found = reported(
            "The trip takes 1 hour by train, 3 hours by bus, and 5 hours on foot.\n",
            Lang::En,
        );
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].column, 16);
    }

    #[test]
    fn an_english_decimal_point_does_not_end_the_sentence() {
        assert_eq!(
            reported(
                "The rate fell from 3.5% to 2.5% and then to 1.5% in March.\n",
                Lang::En
            )
            .len(),
            1
        );
    }

    #[test]
    fn english_values_in_separate_sentences_are_not_counted_together() {
        assert!(reported(
            "It used 10 MB. Then it used 20 MB. Now it uses 30 MB.\n",
            Lang::En
        )
        .is_empty());
    }
}
