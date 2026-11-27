//! 文書を解析し、閾値を外れた指標と局所指摘を一つのレポートにまとめる。
//!
//! 閾値との突き合わせを CLI ではなくここに置くのは、
//! 出力の形（Markdown、JSON、MCP）によらず判定が同じであることを保つためである。
//!
//! 閾値の範囲内にある指標は載せない。トークンを使わずに済ませる。

use crate::lang::Lang;
use crate::markdown::Document;
use crate::metrics;
use crate::profile::Profile;
use crate::register::{self, Reference};
use crate::report::{Direction, DocumentMetric, Report};
use crate::rules;
use crate::tokenizer::Morphology;
use std::collections::{BTreeMap, HashSet};

/// 指標の名前から値へ。名前はプロファイルの鍵と一致させる。
pub fn measure(doc: &Document, lang: Lang, morph: &dyn Morphology) -> BTreeMap<String, f64> {
    let mut out = BTreeMap::new();
    let prose = doc.prose();
    let body = doc.body();
    match lang {
        Lang::Ja => {
            let m = metrics::ja::analyze(&prose, &body, morph);
            out.insert("ja.mattr100".into(), m.mattr100);
            out.insert("ja.renyo_per_1k".into(), m.renyo_per_1k);
            out.insert("ja.te_per_1k".into(), m.te_per_1k);
            out.insert("ja.keishiki_meishi_per_1k".into(), m.keishiki_meishi_per_1k);
            out.insert("ja.demonstrative_per_1k".into(), m.demonstrative_per_1k);
            out.insert("ja.kango_ratio".into(), m.kango_ratio);
            out.insert("ja.kanji_ratio".into(), m.kanji_ratio);
            out.insert("ja.prose_ratio".into(), doc.prose_ratio());
            out.insert("ja.list_ratio".into(), doc.list_ratio());
            // 分母が小さすぎる文書では比を計算しない。載せなければ判定もされない。
            if let Some(r) = m.renyo_te_ratio {
                out.insert("ja.renyo_te_ratio".into(), r);
            }
        }
        Lang::En => {
            let m = metrics::en::analyze(&prose, &body);
            out.insert("en.mattr100".into(), m.mattr100);
            // 比喩の標識は密度に下限を当てる指標であり、語数が少ないと分解能が無い。
            // 値は計算できるが、閾値と比べる意味が無い。経緯は D-43 にある。
            if m.words >= metrics::en::MIN_WORDS_FOR_SIMILE {
                out.insert("en.simile_marker_per_1k".into(), m.simile_marker_per_1k);
            }
            out.insert("en.prose_ratio".into(), doc.prose_ratio());
            out.insert("en.list_ratio".into(), doc.list_ratio());
        }
    }
    out
}

/// 閾値を外れたかどうか。
fn out_of_range(value: f64, threshold: f64, direction: Direction) -> bool {
    match direction {
        Direction::Above => value > threshold,
        Direction::Below => value < threshold,
    }
}

pub fn evaluate(doc: &Document, lang: Lang, morph: &dyn Morphology, profile: &Profile) -> Report {
    evaluate_with_glossary(doc, lang, morph, profile, &HashSet::new())
}

/// 分野で定まった語を渡して判定する。`suikou terms` の出力を渡せば、
/// 分野の語が文体の指摘に出てこなくなる。
pub fn evaluate_with_glossary(
    doc: &Document,
    lang: Lang,
    morph: &dyn Morphology,
    profile: &Profile,
    glossary: &HashSet<String>,
) -> Report {
    let values = measure(doc, lang, morph);
    let mut document = Vec::new();
    for (name, t) in &profile.thresholds {
        let Some(&value) = values.get(name) else {
            continue;
        };
        // 行き過ぎの側を先に見る。両側に出すことはない。
        // 片方を外れていれば反対側は外れていないため、排他で足りる。
        if let Some(bound) = t.overshoot {
            let back = match t.direction {
                Direction::Above => Direction::Below,
                Direction::Below => Direction::Above,
            };
            if out_of_range(value, bound, back) {
                document.push(DocumentMetric {
                    metric: name.clone(),
                    value,
                    threshold: bound,
                    direction: back,
                    severity: t.severity,
                    guidance: t.overshoot_guidance.clone(),
                });
                continue;
            }
        }
        if !out_of_range(value, t.value, t.direction) {
            continue;
        }
        document.push(DocumentMetric {
            metric: name.clone(),
            value,
            threshold: t.value,
            direction: t.direction,
            severity: t.severity,
            guidance: t.guidance.clone(),
        });
    }
    let mut local = rules::check_all(doc, lang, morph);
    // 見出しだけに当たる規則。CLI ではなくここに置く。
    // `evaluate` は lib.rs で再公開された library の入口であり、
    // CLI 側に置くと library の利用者から `maint/numbered-heading` が消える。
    local.extend(crate::headings::check(doc, lang, morph));
    // プロジェクトが定義した名前。本文と見出しの双方を1件に束ねる。
    // `.suikou/defined.toml` が無ければ空の一覧が返り、何も報告しない。
    local.extend(crate::glossary::check_defined(
        doc,
        crate::glossary::defined(),
    ));
    // 文体の規則は日本語だけに当てる。
    // 同じ方法を英語で試したが、話題の語と文体の語を分けられず成立しなかった（D-28）。
    if lang == Lang::Ja {
        local.extend(register::check(doc, morph, Reference::builtin(), glossary));
        local.extend(register::check_katakana(
            doc,
            morph,
            register::katakana_pairs(),
            glossary,
        ));
        // 用語集の表記。形態素解析を要しないため、辞書のない版でも当てられる。
        local.extend(crate::glossary::check(doc, glossary));
    }
    Report { document, local }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokenizer::FakeMorphology;

    fn morph() -> FakeMorphology {
        FakeMorphology::from_spec(
            "設定|名詞|普通名詞||漢 を|助詞|格助詞||和 変更|名詞|普通名詞||漢 \
             し|動詞|非自立可能|連用形-一般|和 て|助詞|接続助詞||和 \
             こと|名詞|普通名詞||和 これ|代名詞|||和 する|動詞|非自立可能|終止形-一般|和",
        )
    }

    // 行き過ぎの検出。指標を下げる目的の書き換えで人間の範囲を割る失敗が
    // D-27 に記録されている。上限だけを判定すると、この失敗を見逃す。
    // 実測では、中止法を避ける指示で ja.renyo_per_1k が 5.13 から 1.34 へ落ち、
    // 15文書のうち3件が 0.000 になった。経緯は D-53 にある。
    #[test]
    fn a_metric_below_its_overshoot_bound_is_reported() {
        let mut p = Profile::builtin("oss").unwrap();
        let t = p.thresholds.get_mut("ja.renyo_te_ratio").unwrap();
        t.overshoot = Some(1.79);
        t.overshoot_guidance = "連用中止を使わなすぎる。人間の範囲へ戻す".to_string();
        // 連用中止が1件、テ形が2件。比は 0.5 で、行き過ぎの境界 1.79 を下回る。
        let src = "設定を変更し、確認する。設定を変更して、確認する。設定を変更して、確認する。\n";
        let d = Document::parse(src);
        let r = evaluate(&d, Lang::Ja, &morph(), &p);
        let m = r
            .document
            .iter()
            .find(|m| m.metric == "ja.renyo_te_ratio")
            .expect("行き過ぎが報告されていない");
        assert_eq!(m.direction, Direction::Below);
        assert_eq!(m.threshold, 1.79);
        assert!(m.guidance.contains("使わなすぎる"), "{:?}", m.guidance);
    }

    // 行き過ぎの境界を持たない指標は、これまでどおり片側だけを判定する。
    #[test]
    fn a_threshold_without_an_overshoot_bound_judges_one_side_only() {
        let p = Profile::builtin("oss").unwrap();
        assert!(
            p.thresholds.values().all(|t| t.overshoot.is_none()),
            "組み込みの oss はまだ行き過ぎの境界を持たない"
        );
        // 連用中止が0件でも、上限しか見ないため報告されない。
        let d = Document::parse("設定を変更する。設定を変更する。設定を変更する。\n");
        let r = evaluate(&d, Lang::Ja, &morph(), &p);
        assert!(!r.document.iter().any(|m| m.metric == "ja.renyo_per_1k"));
    }

    #[test]
    fn metrics_inside_the_range_are_not_reported() {
        let p = Profile::builtin("oss").unwrap();
        // 地の文だけの文書。箇条書き割合は 0 で閾値 0.25 の下にある。
        let d = Document::parse("設定を変更する。設定を変更する。\n");
        let r = evaluate(&d, Lang::Ja, &morph(), &p);
        assert!(
            !r.document.iter().any(|m| m.metric == "ja.list_ratio"),
            "{:?}",
            r.document
        );
    }

    #[test]
    fn metrics_outside_the_range_are_reported_with_guidance() {
        let p = Profile::builtin("oss").unwrap();
        let src = "短い導入。\n\n- ああああ\n- いいいい\n- うううう\n";
        let d = Document::parse(src);
        let r = evaluate(&d, Lang::Ja, &morph(), &p);
        let m = r
            .document
            .iter()
            .find(|m| m.metric == "ja.list_ratio")
            .expect("箇条書き割合が出ていない");
        assert_eq!(m.direction, Direction::Above);
        assert!(!m.guidance.is_empty());
    }

    // 見出しのレイヤーが `evaluate` から呼ばれていることを固定する。
    //
    // このブランチの目的そのものであり、配線を落としても判定の単体テストは
    // すべて通る。ゴールデンテストも `rules::check_all` と
    // `headings::check_numbered` を直に呼ぶため、`evaluate` を通らない。
    #[test]
    fn the_heading_layer_is_wired_into_evaluate() {
        let p = Profile::builtin("oss").unwrap();
        let d = Document::parse("# 題\n\n## 2. 設定を変更する\n\nこれを設定する。\n");
        let r = evaluate(&d, Lang::Ja, &morph(), &p);
        let ids: Vec<&str> = r.local.iter().map(|f| f.rule_id.as_str()).collect();
        assert!(
            ids.contains(&crate::rules::RULE_NUMBERED_HEADING),
            "見出しの連番が evaluate から出ていない: {ids:?}"
        );
        assert!(
            ids.contains(&crate::headings::RULE_HEADING_FORM),
            "章タイトルの形が evaluate から出ていない: {ids:?}"
        );
    }

    // 定義した名前の規則が `evaluate` から呼ばれていることを固定する。
    //
    // 一覧はファイル由来（`.suikou/defined.toml`）であり、テストから注入できない。
    // 一覧が空のときに発火しないことと、規則が `evaluate` の経路に乗っていることを
    // 別々に確かめる。後者は `glossary::check_defined` 側のテストが受け持つ。
    #[test]
    fn the_defined_name_rule_is_wired_into_evaluate() {
        let p = Profile::builtin("oss").unwrap();
        let d = Document::parse("これを設定する。\n");
        let r = evaluate(&d, Lang::Ja, &morph(), &p);
        // 設定ファイルが無い環境では発火しない。配線の有無はここでは判定できない。
        assert!(!r
            .local
            .iter()
            .any(|f| f.rule_id == crate::glossary::RULE_DEFINED));
        // 一覧を渡せば位置が出る。`evaluate` が渡す先が同じ関数であることを示す。
        let list = vec![crate::glossary::Defined {
            name: "doctype".to_string(),
            instead_of: vec!["文書型".to_string()],
            note: String::new(),
        }];
        let d2 = Document::parse("# 題\n\n## 文書型\n\n文書型を設定する。\n");
        let f = crate::glossary::check_defined(&d2, &list).expect("発火していない");
        assert_eq!(f.positions.len(), 2, "{f:?}");
    }

    #[test]
    fn local_findings_are_collected() {
        let d = Document::parse("現在の実装では反映されない。\n");
        let p = Profile::builtin("oss").unwrap();
        let r = evaluate(&d, Lang::Ja, &morph(), &p);
        assert!(r
            .local
            .iter()
            .any(|f| f.rule_id == rules::RULE_TIME_DEPENDENT));
    }

    #[test]
    fn ratio_is_skipped_when_the_denominator_is_too_small() {
        // テ形接続がない文書では比を出さない。
        let d = Document::parse("設定を変更し、設定を変更する。\n");
        let v = measure(&d, Lang::Ja, &morph());
        assert!(!v.contains_key("ja.renyo_te_ratio"));
    }
}
