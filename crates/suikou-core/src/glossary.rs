//! 用語集に沿わない書き方を見る規則。
//!
//! 見るのは2つである。
//!
//! - 表記。同じ語の書き分けを1つに決める。`サーバ` を `サーバー` に寄せる。
//! - 多字の直訳語。英語を一語ずつ写した言い方を、定着した言い方に寄せる。
//!
//! 語の選択そのものは `register/prefer-katakana` が持つ。
//! 同じ箇所を2つの規則が指すと、直す側は同じ指摘を二度読むことになる。
//! この規則は、そちらが持たない表記と多字の直訳語だけを見る。
//!
//! 単字の直訳語（版、枝、題、頭、印）はここで見ない。
//! 部分一致では「問題」の中の「題」を拾ってしまい、形態素解析が要る。
//! `prefer-katakana` が形態素で見ており、重ねる必要がない。
//!
//! 用語集の出どころは `data/glossary_ja.toml` にある。
//! 表記は JTCA の規約を出発点にして参照コーパスで確かめ、
//! 規約と実測が食い違う語は実測に従っている。

use crate::markdown::{BlockKind, Document};
use crate::report::{LocalFinding, Position, Severity};
use serde::Deserialize;
use std::collections::HashSet;
use std::sync::OnceLock;

pub const RULE_VARIANT: &str = "glossary/variant";

#[derive(Debug, Deserialize)]
struct Raw {
    #[serde(default)]
    orthography: Vec<Orthography>,
    #[serde(default)]
    term: Vec<Term>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Orthography {
    pub preferred: String,
    pub variants: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Term {
    pub concept: String,
    pub preferred: String,
    #[serde(default)]
    pub rejected: Vec<String>,
    /// 文字どおりの意味で使う形。ここに当たる箇所は置き換えない。
    #[serde(default)]
    pub keep: Vec<String>,
    /// 単字の漢字を見つける形として扱うかどうか。既定では扱わない。
    /// 部分一致で誤るため、前後を見て複合語を外せると確かめた項目にだけ与える。
    #[serde(default)]
    pub single_kanji: bool,
}

/// 置き換えの一覧。見つける形と、寄せる先を持つ。
pub struct Entry {
    pub from: String,
    pub to: String,
    /// この形の中に現れる場合は見送る。
    pub keep: Vec<String>,
    /// 直後に長音符号が続く場合は見送る。`サーバ` と `サーバー` を分けるために要る。
    pub guard_choon: bool,
    /// 単字の漢字を見つける形に持つ項目。前後が漢字かカタカナなら複合語の一部であり、
    /// その場合は見送る。`語` を見つけつつ `漢語` と `自立語` と `語彙` を外すために要る。
    pub guard_compound: bool,
}

/// 寄せる先が見つける形を含む場合、その中の一致は見送る。
///
/// `外す` を `除外する` に寄せると、`除外する` の中に `外す` が現れる。
/// 守らないと、直した先がまた指摘され、直し続けても終わらない。
fn inside_target(text: &str, at: usize, e: &Entry) -> bool {
    if !e.to.contains(&e.from) {
        return false;
    }
    text.match_indices(e.to.as_str())
        .any(|(ts, _)| ts <= at && at + e.from.len() <= ts + e.to.len())
}

/// 用語の置き場は効き方で分ける。混ぜると、どちらの性質で動いているか分からなくなる。
///
/// 効き方は3つに分かれる。「外す」と「指摘する」の2つではない。
///
/// | 置き方 | 置き場 | 効き方 | severity |
/// |---|---|---|---|
/// | 定義した名前 | `.suikou/defined.toml` | ほかの呼び方を誤りとする | error |
/// | 認めた語 | `.suikou/terms.toml`、`register-allow.toml` | 指摘から外す | — |
/// | 一般語の選好 | 同梱の `glossary_ja.toml`、`.suikou/glossary.toml` | 選ばなかった側を指摘する | warning |
///
/// 定義した名前でいちばん強いのは、指摘から外すことではなく、
/// ほかの呼び方を誤りとすることである。
/// 定義した名前を別の語で呼ぶと、読み手は同じものを別のものと読む。
/// これは揃っていないという問題ではなく、意味が通らないという問題である。
///
/// 一方で選好は、どちらでも意味が通る語を1つに揃えるだけである。
/// `基準値` と `ベースライン` はどちらも誤りではない。
pub fn entries() -> &'static Vec<Entry> {
    static E: OnceLock<Vec<Entry>> = OnceLock::new();
    E.get_or_init(|| {
        let raw: Raw = toml::from_str(include_str!("../data/glossary_ja.toml"))
            .expect("同梱の glossary_ja.toml を読めない");
        let mut out = build(&raw);
        if let Ok(src) = std::fs::read_to_string(".suikou/glossary.toml") {
            if let Ok(project) = toml::from_str::<Raw>(&src) {
                merge(&mut out, build(&project));
            }
        }
        out
    })
}

/// プロジェクトの選好を同梱の上に重ねる。
///
/// 同じ語に触れる同梱の項目を外してから足す。
/// 外さないと、同梱が `サーバ→サーバー`、プロジェクトが `サーバー→サーバ` を持ち、
/// どちらに書いても指摘される行き止まりになる。
fn merge(out: &mut Vec<Entry>, project: Vec<Entry>) {
    for p in project {
        out.retain(|e| e.from != p.from && e.to != p.from && e.from != p.to && e.to != p.to);
        out.push(p);
    }
}

fn build(raw: &Raw) -> Vec<Entry> {
    let mut out = Vec::new();
    for o in &raw.orthography {
        for v in &o.variants {
            // 寄せる先が見つける形を含む場合だけ、長音の番を置く。
            // `サーバ` は `サーバー` の一部であり、守らないと正しい表記を指摘する。
            let guard_choon = o.preferred.starts_with(v.as_str());
            out.push(Entry {
                from: v.clone(),
                to: o.preferred.clone(),
                keep: Vec::new(),
                guard_choon,
                guard_compound: false,
            });
        }
    }
    for t in &raw.term {
        for r in &t.rejected {
            // 単字は部分一致で誤るため、既定では見ない。`single_kanji` を与えた
            // 項目だけ、前後を見て複合語を外したうえで見る。仮名1文字は助詞と
            // 区別できないため、与えられていても見ない。
            let single = r.chars().count() == 1;
            if single && !(t.single_kanji && r.chars().next().is_some_and(is_kanji)) {
                continue;
            }
            out.push(Entry {
                from: r.clone(),
                to: t.preferred.clone(),
                keep: t.keep.clone(),
                guard_choon: false,
                guard_compound: single,
            });
        }
    }
    out
}

/// 用語集の語をすべて返す。許可の一覧と突き合わせるために公開する。
pub fn concepts() -> Vec<String> {
    let raw: Raw = toml::from_str(include_str!("../data/glossary_ja.toml")).expect("読めない");
    raw.term.iter().map(|t| t.concept.clone()).collect()
}

fn body_blocks(doc: &Document) -> impl Iterator<Item = &crate::markdown::Block> {
    doc.blocks
        .iter()
        .filter(|b| matches!(b.kind, BlockKind::Prose | BlockKind::ListItem))
}

pub fn check(doc: &Document, allow: &HashSet<String>) -> Option<LocalFinding> {
    let mut positions: Vec<Position> = Vec::new();
    for b in body_blocks(doc) {
        for e in entries() {
            if allow.contains(&e.from) {
                continue;
            }
            for (at, _) in b.text.match_indices(&e.from) {
                let rest = &b.text[at + e.from.len()..];
                if e.guard_choon && rest.starts_with('ー') {
                    continue;
                }
                if inside_target(&b.text, at, e) {
                    continue;
                }
                if e.guard_compound && in_compound(&b.text, at, e.from.len()) {
                    continue;
                }
                // 文字どおりの意味で使う形に入っている箇所は置き換えない。
                if e.keep.iter().any(|k| {
                    b.text
                        .match_indices(k.as_str())
                        .any(|(ks, _)| ks <= at && at + e.from.len() <= ks + k.len())
                }) {
                    continue;
                }
                let column = b.text[..at].chars().count() + 1;
                let excerpt: String = b.text.chars().take(40).collect();
                positions.push(Position {
                    line: b.line,
                    column,
                    text: format!("{}→{}｜{excerpt}", e.from, e.to),
                });
            }
        }
    }
    if positions.is_empty() {
        return None;
    }
    positions.sort_by_key(|p| (p.line, p.column));
    positions.dedup_by_key(|p| (p.line, p.column));
    let total = positions.len();
    let kept: Vec<Position> = positions
        .into_iter()
        .take(crate::report::Report::MAX_POSITIONS_PER_RULE)
        .collect();
    Some(LocalFinding {
        rule_id: RULE_VARIANT.to_string(),
        severity: Severity::Warning,
        message: "用語集の表記と違う。示した形に寄せる".to_string(),
        truncated: total - kept.len(),
        positions: kept,
    })
}

#[cfg(test)]
mod tests {

    #[test]
    fn 単字の漢字は複合語の中では当たらない() {
        let doc = crate::markdown::Document::parse(
            "意味の狭い語を選ぶ。漢語と和語と自立語とカタカナ語と語彙は複合語である。\n",
        );
        let f = check(&doc, &HashSet::new()).expect("単独の語を見つける");
        assert_eq!(f.positions.len(), 1, "{:?}", f.positions);
        assert!(
            f.positions[0].text.starts_with("語→単語"),
            "{:?}",
            f.positions[0]
        );
    }
    use super::*;

    fn none() -> HashSet<String> {
        HashSet::new()
    }

    #[test]
    fn flags_a_variant_spelling() {
        let d = Document::parse("サーバの設定を変更する。\n");
        let f = check(&d, &none()).unwrap();
        assert_eq!(f.rule_id, RULE_VARIANT);
        assert_eq!(f.severity, Severity::Warning);
        assert!(f.positions[0].text.starts_with("サーバ→サーバー"));
    }

    // 寄せる先そのものを指摘してはならない。
    #[test]
    fn the_preferred_spelling_is_not_flagged() {
        for src in ["サーバーの設定を変更する。\n", "ユーザーに権限を与える。\n"]
        {
            assert!(check(&Document::parse(src), &none()).is_none(), "{src}");
        }
    }

    // 向きは語ごとに違う。一律ではない。
    // `クラスター` は長音あり、`コンテナ` は長音なしが実測で優勢である。
    #[test]
    fn the_direction_differs_by_word() {
        for (bad, good) in [("コンテナー", "コンテナ"), ("クラスタ", "クラスター")]
        {
            let d = Document::parse(&format!("{bad}を起動する。\n"));
            let f = check(&d, &none()).unwrap();
            assert!(
                f.positions[0].text.starts_with(&format!("{bad}→{good}")),
                "{:?}",
                f.positions[0].text
            );
            let ok = format!("{good}を起動する。\n");
            assert!(check(&Document::parse(&ok), &none()).is_none(), "{good}");
        }
    }

    #[test]
    fn flags_a_multi_character_calque() {
        let d = Document::parse("根因を記録する。\n");
        let f = check(&d, &none()).unwrap();
        assert!(f.positions[0].text.starts_with("根因→根本原因"));
    }

    // 単字は部分一致で誤る。`問題` の中の `題` を拾ってはならない。
    #[test]
    fn a_noun_that_only_generated_documents_use_is_flagged_with_a_descriptive_phrase() {
        let d = Document::parse(
            "設定ファイルを正本とする。古い設定は撤去した。関数を改名した。検査を新設した。\n",
        );
        let f = check(&d, &none()).unwrap();
        let shown: Vec<&str> = f
            .positions
            .iter()
            .filter_map(|p| p.text.split('｜').next())
            .collect();
        assert_eq!(
            shown,
            [
                "正本→唯一の参照元",
                "撤去→削除",
                "改名→リネーム",
                "新設→追加"
            ]
        );
    }

    #[test]
    fn a_noun_that_generated_documents_use_far_more_often_is_flagged() {
        let d = Document::parse(
            "実測で決める。エラーの文言を直す。依頼の文面を読む。処理の入口を探す。実装を点検する。見本の文書を置く。実害は無い。\n",
        );
        let f = check(&d, &none()).unwrap();
        let shown: Vec<&str> = f
            .positions
            .iter()
            .filter_map(|p| p.text.split('｜').next())
            .collect();
        assert_eq!(
            shown,
            [
                "実測→計測",
                "文言→メッセージ",
                "文面→文章",
                "入口→エントリーポイント",
                "点検→確認",
                "見本→サンプル",
                "実害→実際の問題"
            ]
        );
    }

    #[test]
    fn a_trade_fair_and_a_doorway_are_not_flagged() {
        let d = Document::parse("見本市の出入口に立つ。本文言語を判定する。\n");
        assert!(check(&d, &none()).is_none());
    }

    #[test]
    fn a_word_that_only_spans_two_other_words_is_not_flagged() {
        let d = Document::parse("最新設定を読み込む。\n");
        assert!(check(&d, &none()).is_none());
    }

    #[test]
    fn a_single_character_kana_entry_is_left_to_the_morphological_rule() {
        // 単字でも、漢字1文字なら前後を見て複合語を外せる。仮名1文字は助詞と
        // 区別できないため、いまも項目にしない。
        for e in entries() {
            if e.from.chars().count() >= 2 {
                continue;
            }
            let c = e.from.chars().next().expect("1文字ある");
            assert!(is_kanji(c), "仮名1文字の項目がある: {}", e.from);
            assert!(e.guard_compound, "単字に複合語の番が無い: {}", e.from);
        }
        assert!(check(&Document::parse("問題を記録する。\n"), &none()).is_none());
    }

    // 文字どおりの意味で使う形は置き換えない。
    #[test]
    fn a_literal_sense_is_kept() {
        assert!(check(&Document::parse("基準値を上回る。\n"), &none()).is_none());
    }

    #[test]
    fn an_allowed_word_is_skipped() {
        let allow: HashSet<String> = ["サーバ".to_string()].into_iter().collect();
        assert!(check(&Document::parse("サーバの設定。\n"), &allow).is_none());
    }

    // 見出しとコードは対象にしない。地の文と箇条書きだけを見る。
    #[test]
    fn a_heading_is_not_checked() {
        assert!(check(&Document::parse("## サーバの設定\n"), &none()).is_none());
    }

    #[test]
    fn every_entry_declares_both_sides() {
        for e in entries() {
            assert!(!e.from.is_empty() && !e.to.is_empty());
            assert_ne!(e.from, e.to);
        }
    }

    #[test]
    fn concepts_are_named() {
        let c = concepts();
        assert!(c.iter().all(|x| !x.is_empty()));
        assert!(c.contains(&"version".to_string()));
    }
}

#[cfg(test)]
mod merge_tests {
    use super::*;

    fn raw(src: &str) -> Raw {
        toml::from_str(src).unwrap()
    }

    // プロジェクトの選好は同梱に足せる。
    #[test]
    fn a_project_entry_is_added() {
        let mut out = build(&raw(
            "[[orthography]]\npreferred = \"サーバー\"\nvariants = [\"サーバ\"]\n",
        ));
        merge(
            &mut out,
            build(&raw(
                "[[orthography]]\npreferred = \"キュー\"\nvariants = [\"待ち行列\"]\n",
            )),
        );
        assert_eq!(out.len(), 2);
        assert!(out.iter().any(|e| e.from == "待ち行列"));
    }

    // 同じ語に触れる同梱の項目を覆せる。
    // 覆さないと、どちらに書いても指摘される行き止まりになる。
    #[test]
    fn a_project_entry_reverses_a_builtin_one() {
        let mut out = build(&raw(
            "[[orthography]]\npreferred = \"サーバー\"\nvariants = [\"サーバ\"]\n",
        ));
        merge(
            &mut out,
            build(&raw(
                "[[orthography]]\npreferred = \"サーバ\"\nvariants = [\"サーバー\"]\n",
            )),
        );
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].from, "サーバー");
        assert_eq!(out[0].to, "サーバ");
    }

    // 同梱の `keep` もプロジェクトの側で置き換えられる。
    #[test]
    fn a_project_entry_replaces_the_keep_list() {
        let mut out = build(&raw(
            "[[term]]\nconcept = \"baseline\"\npreferred = \"ベースライン\"\n\
             rejected = [\"基準線\"]\nkeep = [\"基準の実装\"]\n",
        ));
        merge(
            &mut out,
            build(&raw(
                "[[term]]\nconcept = \"baseline\"\npreferred = \"ベースライン\"\n\
                 rejected = [\"基準線\"]\nkeep = [\"基準線形\"]\n",
            )),
        );
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].keep, vec!["基準線形".to_string()]);
    }
}

pub const RULE_DEFINED: &str = "glossary/defined-name";

/// プロジェクトが定義した名前。`.suikou/defined.toml` に書く。
#[derive(Debug, Clone, Deserialize)]
pub struct Defined {
    /// 定義した名前。この語で呼ぶ。
    pub name: String,
    /// この名前で呼ぶべきものを指す、ほかの言い方。書いたら誤りとする。
    pub instead_of: Vec<String>,
    /// なぜその名前にしたか。指摘に添えて出す。
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Deserialize, Default)]
struct RawDefined {
    #[serde(default)]
    defined: Vec<Defined>,
}

pub fn defined() -> &'static Vec<Defined> {
    static D: OnceLock<Vec<Defined>> = OnceLock::new();
    D.get_or_init(|| {
        std::fs::read_to_string(".suikou/defined.toml")
            .ok()
            .and_then(|s| toml::from_str::<RawDefined>(&s).ok())
            .unwrap_or_default()
            .defined
    })
}

/// 定義した名前以外の呼び方を見る。
///
/// severity は error とする。選好の警告とは性質が違う。
/// 定義した名前を別の語で呼ぶと、読み手は同じものを別のものと読む。
/// 定義した名前以外の呼び方の位置。対象範囲は呼び出し側がブロックで決める。
///
/// 本文と見出しの双方から呼ぶ。固有名の統一は文体ではなく識別子の問題であり、
/// 見出しで別の呼び方をすれば読み手は同じものだと分からない。
/// 漢字かどうか。長い語の一部に当たった一致を見送るために使う。
fn is_kanji(c: char) -> bool {
    ('\u{4e00}'..='\u{9fff}').contains(&c)
}

/// 一致が長い語の一部であるかどうか。
///
/// 直前が漢字で、一致も漢字で始まる場合は、漢字の連なりが境界をまたいでいる。
/// `誤検出率` の中の `検出率` がこれに当たる。`誤検出率` は別の語であり、
/// `発火率` の言い換えではない。error の重大度で出すため、この見送りが要る。
///
/// 直前が仮名の場合は見送らない。`承認済み構成ファイル` の `構成ファイル` は
/// 長い語の一部ではなく、定義した名前の言い換えである。
/// 単字の見つける形が複合語の一部かどうか。前か後ろが漢字かカタカナなら一部とみなす。
fn in_compound(text: &str, at: usize, len: usize) -> bool {
    let joins = |c: char| is_kanji(c) || ('ァ'..='ヶ').contains(&c) || c == 'ー';
    text[..at].chars().next_back().is_some_and(joins)
        || text[at + len..].chars().next().is_some_and(joins)
}

fn inside_longer_word(text: &str, at: usize, other: &str) -> bool {
    let Some(first) = other.chars().next() else {
        return false;
    };
    if !is_kanji(first) {
        return false;
    }
    text[..at].chars().next_back().is_some_and(is_kanji)
}

pub(crate) fn defined_hits(blocks: &[&crate::markdown::Block], list: &[Defined]) -> Vec<Position> {
    let mut positions = Vec::new();
    for b in blocks {
        for d in list {
            for other in &d.instead_of {
                for (at, _) in b.text.match_indices(other.as_str()) {
                    if inside_longer_word(&b.text, at, other) {
                        continue;
                    }
                    let column = b.text[..at].chars().count() + 1;
                    let note = if d.note.is_empty() {
                        String::new()
                    } else {
                        format!("（{}）", d.note)
                    };
                    positions.push(Position {
                        line: b.line,
                        column,
                        text: format!("{other}→{}{note}", d.name),
                    });
                }
            }
        }
    }
    positions
}

/// 定義した名前以外の呼び方を見る。
///
/// 本文と見出しの双方を1件の指摘に束ねる。識別子ごとに `LocalFinding` を
/// 1件に保たないと、`report.rs` の `to_markdown` が説明文を二度出す。
pub fn check_defined(doc: &Document, list: &[Defined]) -> Option<LocalFinding> {
    let body: Vec<&crate::markdown::Block> = body_blocks(doc).collect();
    let mut positions = defined_hits(&body, list);
    positions.extend(crate::headings::defined_positions(doc, list));
    if positions.is_empty() {
        return None;
    }
    positions.sort_by_key(|p| (p.line, p.column));
    positions.dedup_by_key(|p| (p.line, p.column));
    let total = positions.len();
    let kept: Vec<Position> = positions
        .into_iter()
        .take(crate::report::Report::MAX_POSITIONS_PER_RULE)
        .collect();
    Some(LocalFinding {
        rule_id: RULE_DEFINED.to_string(),
        severity: Severity::Error,
        message: "定義した名前を別の語で呼んでいる。定義した名前に戻す".to_string(),
        truncated: total - kept.len(),
        positions: kept,
    })
}

#[cfg(test)]
mod target_tests {
    use super::*;

    // 本文と見出しの双方に当たっても指摘は1件に束ねる。
    // 2件返すと `report.rs` の `to_markdown` が説明文を二度出す。
    // 長い語の一部に当たった一致は見送る。`誤検出率` は `検出率` を含むが
    // 別の語である。error の重大度で出すため、見送らないと正しい本文に出る。
    #[test]
    fn a_match_inside_a_longer_word_is_skipped() {
        let list = vec![Defined {
            name: "発火率".to_string(),
            instead_of: vec!["検出率".to_string()],
            note: String::new(),
        }];
        let doc = crate::markdown::Document::parse("# 題\n\n誤検出率を測る。\n");
        let body: Vec<&crate::markdown::Block> = doc.blocks.iter().collect();
        assert!(defined_hits(&body, &list).is_empty());
        let doc = crate::markdown::Document::parse("# 題\n\nその検出率を測る。\n");
        let body: Vec<&crate::markdown::Block> = doc.blocks.iter().collect();
        assert_eq!(defined_hits(&body, &list).len(), 1);
    }

    #[test]
    fn defined_name_findings_from_prose_and_headings_are_one() {
        let list = vec![Defined {
            name: "doctype".to_string(),
            instead_of: vec!["文書型".to_string()],
            note: String::new(),
        }];
        let d = Document::parse("# 標題\n\n## 文書型の一覧\n\n文書型を宣言する。\n");
        let f = check_defined(&d, &list).expect("発火していない");
        assert_eq!(f.rule_id, RULE_DEFINED);
        assert_eq!(f.positions.len(), 2, "{f:?}");
        assert_eq!(f.positions[0].line, 3);
        assert_eq!(f.positions[1].line, 5);
    }

    // 寄せる先が見つける形を含む場合がある。`除外する` の中に `外す` がある。
    // 直した先をまた指摘すると、直し続けても終わらない。
    #[test]
    fn a_match_inside_the_target_is_skipped() {
        assert!(check(&Document::parse("対象から除外する。\n"), &HashSet::new()).is_none());
    }

    #[test]
    fn the_form_itself_is_still_flagged() {
        let d = Document::parse("対象から外す。\n");
        let f = check(&d, &HashSet::new()).unwrap();
        assert!(f.positions[0].text.starts_with("外す→除外する"));
    }

    // 同じ行に両方ある場合、直していない側だけを指摘する。
    #[test]
    fn only_the_unfixed_one_is_flagged() {
        let d = Document::parse("片方は除外するが、もう片方は外す。\n");
        let f = check(&d, &HashSet::new()).unwrap();
        assert_eq!(f.positions.len(), 1, "{:?}", f.positions);
    }
}
