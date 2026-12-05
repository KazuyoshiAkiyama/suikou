use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use regex::Regex;

use crate::lang::Lang;
use crate::markdown::{Block, BlockKind, Document};
use crate::report::{LocalFinding, Position, Report, Severity};

pub const RULE_SECTION_NUMBER_ORDER: &str = "maint/section-number-order";
pub const RULE_SECTION_REFERENCE: &str = "maint/section-reference";

type SectionNumber = Vec<u32>;

fn heading_number_pattern() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(
            r"^(#{1,6})\s*第?\s*(?:([0-9０-９]+(?:[.．][0-9０-９]+)+)[.．]?(?:\s|$)|([0-9０-９]+)\s*[.．、)）章節])",
        )
        .unwrap()
    })
}

fn reference_pattern(lang: Lang) -> &'static Regex {
    static JA: OnceLock<Regex> = OnceLock::new();
    static EN: OnceLock<Regex> = OnceLock::new();
    match lang {
        Lang::Ja => JA.get_or_init(|| {
            Regex::new(r"(?:第\s*)?([0-9０-９]+(?:[.．][0-9０-９]+)*)\s*(?:章|節)").unwrap()
        }),
        Lang::En => EN.get_or_init(|| {
            Regex::new(r"(?:\b[Ss]ections?|\b[Cc]hapters?|§)\s*([0-9]+(?:\.[0-9]+)*)").unwrap()
        }),
    }
}

fn names_another_document() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(
            r"(RFC|KEP|ADR|ISO|IEC|IEEE|JIS)\s*[-/]?\s*[0-9]|\.(md|pdf|html)\b|第\s*[0-9０-９]+\s*(部|編)",
        )
        .unwrap())
}

fn parse_number(digits_and_dots: &str) -> Option<SectionNumber> {
    digits_and_dots
        .split(['.', '．'])
        .map(|part| {
            part.chars()
                .map(|c| match c {
                    '０'..='９' => char::from_u32(c as u32 - '０' as u32 + '0' as u32).unwrap(),
                    other => other,
                })
                .collect::<String>()
                .parse()
                .ok()
        })
        .collect()
}

struct NumberedHeading<'a> {
    block: &'a Block,
    level: usize,
    number: SectionNumber,
}

fn is_title(index_among_headings: usize, block: &Block) -> bool {
    index_among_headings == 0 && block.raw.trim_start().starts_with("# ")
}

fn numbered_headings(doc: &Document) -> Vec<(usize, Option<NumberedHeading<'_>>)> {
    let mut numbers_seen: BTreeSet<SectionNumber> = BTreeSet::new();
    doc.blocks
        .iter()
        .filter(|b| b.kind == BlockKind::Heading)
        .enumerate()
        .filter(|(i, b)| !is_title(*i, b))
        .map(|(_, block)| {
            let level = block
                .raw
                .trim_start()
                .chars()
                .take_while(|c| *c == '#')
                .count();
            let numbered = heading_number_pattern()
                .captures(block.raw.trim())
                .and_then(|c| parse_number(c.get(2).or(c.get(3))?.as_str()))
                .filter(|number| {
                    number.len() == 1 || numbers_seen.contains(&number[..number.len() - 1])
                })
                .map(|number| {
                    numbers_seen.insert(number.clone());
                    NumberedHeading {
                        block,
                        level,
                        number,
                    }
                });
            (level, numbered)
        })
        .collect()
}

fn starts_a_sequence(number: &[u32]) -> bool {
    matches!(number.last(), Some(0 | 1))
}

fn follows(number: &[u32], previous: &[u32]) -> bool {
    let is_first_child = number.len() == previous.len() + 1
        && number[..previous.len()] == *previous
        && starts_a_sequence(number);
    let is_next_sibling_of_an_ancestor = number.len() <= previous.len()
        && number[..number.len() - 1] == previous[..number.len() - 1]
        && number[number.len() - 1] == previous[number.len() - 1] + 1;
    is_first_child || is_next_sibling_of_an_ancestor
}

fn display(number: &[u32]) -> String {
    number
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(".")
}

fn finding(rule: &str, message: &str, positions: Vec<Position>) -> Option<LocalFinding> {
    if positions.is_empty() {
        return None;
    }
    let total = positions.len();
    let kept: Vec<Position> = positions
        .into_iter()
        .take(Report::MAX_POSITIONS_PER_RULE)
        .collect();
    Some(LocalFinding {
        rule_id: rule.to_string(),
        severity: Severity::Warning,
        message: message.to_string(),
        truncated: total - kept.len(),
        positions: kept,
    })
}

fn out_of_order(headings: &[(usize, Option<NumberedHeading<'_>>)]) -> Vec<Position> {
    let mut last_number_at_level: BTreeMap<usize, SectionNumber> = BTreeMap::new();
    let mut last_number: Option<SectionNumber> = None;
    let mut positions = Vec::new();
    for (level, numbered) in headings {
        last_number_at_level.retain(|deeper, _| deeper <= level);
        let Some(heading) = numbered else {
            continue;
        };
        let number = &heading.number;
        let previous_at_level = last_number_at_level.get(&heading.level);
        let in_order = match (&last_number, previous_at_level) {
            (None, _) => starts_a_sequence(number),
            (Some(previous), same_level) => {
                follows(number, previous)
                    || same_level.is_some_and(|p| follows(number, p))
                    || (same_level.is_none() && number.len() == 1 && starts_a_sequence(number))
            }
        };
        if !in_order {
            let mut position = crate::rules::pos_of(heading.block);
            if let Some(previous) = previous_at_level.or(last_number.as_ref()) {
                position.text = format!("{}（前の番号は {}）", position.text, display(previous));
            }
            positions.push(position);
        }
        last_number_at_level.insert(heading.level, number.clone());
        last_number = Some(number.clone());
    }
    positions
}

fn dangling_references(
    doc: &Document,
    lang: Lang,
    existing: &BTreeSet<SectionNumber>,
) -> Vec<Position> {
    let mut positions = Vec::new();
    for block in doc.blocks.iter().filter(|b| b.kind != BlockKind::Heading) {
        if names_another_document().is_match(&block.text) {
            continue;
        }
        for captures in reference_pattern(lang).captures_iter(&block.text) {
            let whole = captures.get(0).unwrap();
            let Some(number) = parse_number(&captures[1]) else {
                continue;
            };
            if existing.contains(&number) {
                continue;
            }
            positions.push(Position {
                line: block.line,
                column: block.text[..whole.start()].chars().count() + 1,
                text: crate::rules::excerpt_at(
                    &block.text,
                    whole.start(),
                    whole.as_str().chars().count(),
                    lang,
                ),
            });
        }
    }
    positions
}

pub fn check(doc: &Document, lang: Lang) -> Vec<LocalFinding> {
    let headings = numbered_headings(doc);
    let existing: BTreeSet<SectionNumber> = headings
        .iter()
        .filter_map(|(_, h)| h.as_ref().map(|h| h.number.clone()))
        .collect();
    if existing.len() < 2 {
        return Vec::new();
    }
    let mut out = Vec::new();
    out.extend(finding(
        RULE_SECTION_NUMBER_ORDER,
        "見出しの節の番号が連続していない。番号を振り直す",
        out_of_order(&headings),
    ));
    out.extend(finding(
        RULE_SECTION_REFERENCE,
        "参照している番号の節が文書に無い。参照を修正する",
        dangling_references(doc, lang, &existing),
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule_ids(src: &str, lang: Lang) -> Vec<String> {
        check(&Document::parse(src), lang)
            .into_iter()
            .map(|f| f.rule_id)
            .collect()
    }

    fn positions(src: &str, rule: &str) -> Vec<Position> {
        check(&Document::parse(src), Lang::Ja)
            .into_iter()
            .find(|f| f.rule_id == rule)
            .map_or_else(Vec::new, |f| f.positions)
    }

    #[test]
    fn consecutive_numbers_with_subsections_are_not_reported() {
        let src = "# 題\n\n## 1. 概要\n\n本文。\n\n### 1.1 目的\n\n本文。\n\n### 1.2 範囲\n\n本文。\n\n## 2. 設計\n\n1.2 節を参照。\n\n### 2.1 構成\n\n本文。\n";
        assert!(rule_ids(src, Lang::Ja).is_empty());
    }

    #[test]
    fn a_skipped_number_is_reported_at_the_heading_after_the_gap() {
        let src = "# 題\n\n## 1. 概要\n\n本文。\n\n## 3. 設計\n\n本文。\n\n## 4. 運用\n\n本文。\n";
        let p = positions(src, RULE_SECTION_NUMBER_ORDER);
        assert_eq!(p.len(), 1, "{p:?}");
        assert_eq!(p[0].line, 7);
        assert!(p[0].text.contains("前の番号は 1"), "{}", p[0].text);
    }

    #[test]
    fn a_repeated_number_and_a_skipped_subsection_are_reported() {
        let src =
            "# 題\n\n## 1. 概要\n\n本文。\n\n## 1. 設計\n\n本文。\n\n### 1.2 構成\n\n本文。\n";
        assert_eq!(positions(src, RULE_SECTION_NUMBER_ORDER).len(), 2);
    }

    #[test]
    fn single_numbers_that_restart_under_each_parent_are_not_reported() {
        let src = "# 題\n\n## 1. 概要\n\n### 1. 目的\n\n### 2. 範囲\n\n## 2. 設計\n\n### 1. 構成\n\n### 2. 動作\n";
        assert!(rule_ids(src, Lang::Ja).is_empty());
    }

    #[test]
    fn numbered_headings_at_one_level_are_not_reported() {
        let src = "# 題\n\n## 1. 概要\n\n## 1.1 目的\n\n## 1.2 範囲\n\n## 2. 設計\n\n## 2.1 構成\n\n## 付録\n\n## 3. 運用\n";
        assert!(rule_ids(src, Lang::Ja).is_empty());
    }

    #[test]
    fn version_headings_are_not_section_numbers() {
        let src =
            "# 変更の履歴\n\n## 0.7.0\n\n変更。\n\n## 0.6.0\n\n変更。\n\n## 0.5.2\n\n変更。\n";
        assert!(rule_ids(src, Lang::Ja).is_empty());
    }

    #[test]
    fn a_reference_to_a_missing_section_is_reported() {
        let src = "# 題\n\n## 1. 概要\n\n詳細は 2.3 節と第4章を参照。\n\n## 2. 設計\n\n### 2.1 構成\n\n1章を参照。\n";
        let p = positions(src, RULE_SECTION_REFERENCE);
        assert_eq!(p.len(), 2, "{p:?}");
        assert_eq!(p[0].line, 5);
    }

    #[test]
    fn a_reference_in_a_sentence_that_names_another_document_is_not_reported() {
        let src = "# 題\n\n## 1. 概要\n\nRFC 7322 の 4.3 節に従う。\n\n## 2. 設計\n\n本文。\n";
        assert!(rule_ids(src, Lang::Ja).is_empty());
    }

    #[test]
    fn a_reference_into_another_file_or_another_part_is_not_reported() {
        let src = "# 題\n\n## 1. 概要\n\nagent.md の 7.4 節を参照。\n\n第2部第6章に規定する。\n\n## 2. 設計\n\n本文。\n";
        assert!(rule_ids(src, Lang::Ja).is_empty());
    }

    #[test]
    fn a_document_without_numbered_headings_is_not_checked() {
        let src = "# 題\n\n## 概要\n\n仕様書の 4.3 節を参照。\n\n## 設計\n\n本文。\n";
        assert!(rule_ids(src, Lang::Ja).is_empty());
    }

    #[test]
    fn an_english_reference_to_a_missing_section_is_reported() {
        let src = "# Title\n\n## 1. Summary\n\nSee Section 2.2 and Section 2.1.\n\n## 2. Design\n\n### 2.1 Layout\n\nText.\n";
        assert_eq!(rule_ids(src, Lang::En), vec![RULE_SECTION_REFERENCE]);
    }
}
