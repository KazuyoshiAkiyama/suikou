//! 閾値のプロファイル。
//!
//! 初期値は corpus/baselines.toml の実測値から導いた。
//! ジャンルによる変動が大きいため、`suikou baseline` で自前のコーパスから作り直せるようにする。

use crate::report::{Direction, Severity};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Threshold {
    pub value: f64,
    pub direction: Direction,
    pub severity: Severity,
    pub guidance: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    /// 指標名から閾値へ。指標名は "ja.renyo_te_ratio" のような形にする。
    pub thresholds: BTreeMap<String, Threshold>,
    /// ドキュメントタイプごとの調整。ドキュメントタイプを宣言した文書にだけ重ねる。
    ///
    /// 同じ閾値を README と参照の文書に当てることはできない。
    /// 著名な OSS の README 240件（英語）では `en.mattr100` が 70% で発火し、
    /// 参照コーパス 652件では 15% であった。差は 4.7 倍である。
    /// 発火率が 70% の指標は、ドキュメントタイプと閾値が合っていないことを示す。経緯は D-41 にある。
    #[serde(default)]
    pub doctype: BTreeMap<String, DoctypeAdjust>,
}

/// ドキュメントタイプごとの調整。閾値と、黙らせる局所の規則を持つ。
///
/// `reason` は調整の経緯を残すために置く。
/// 緩めた判断は、後から読む人が同じ検討を繰り返さずに済む形で残す。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DoctypeAdjust {
    /// なぜこのドキュメントタイプで変えたのか。実測した値か、利用者との調整の結果を書く。
    #[serde(default)]
    pub reason: String,
    /// このドキュメントタイプでは出さない指標の名前。
    #[serde(default)]
    pub disable: Vec<String>,
    /// このドキュメントタイプでは出さない局所の規則の id。`structure/long-paragraph` のような形にする。
    #[serde(default)]
    pub rules: Vec<String>,
    /// このドキュメントタイプで差し替える閾値。書いた欄だけを変える。
    #[serde(default)]
    pub thresholds: BTreeMap<String, ThresholdPatch>,
}

/// プロファイルに重ねる上書き。`.suikou/profile.toml` に書く。
///
/// プロファイルごと差し替えると、変えたい1つの値のために全部を写すことになる。
/// 写した側は、組み込みの値が変わっても追従しない。
/// 変えたい閾値だけを書けるようにして、残りは組み込みのままにする。
///
/// 漢語率と漢字率は分野によって幅が大きく、どこを警告とするかは文書の性質で変わる。
/// この上書きは、その判断をプロジェクトに渡すために置く。
#[derive(Debug, Clone, Default, Deserialize)]
pub struct ProfileOverride {
    /// なぜこのプロジェクトで閾値を変えたのか。実測した値か、利用者との調整の結果を書く。
    ///
    /// プロジェクト単位の緩和は、組み込みのプロファイルを置き換えるものではない。
    /// その範囲を取り違えると、ツールの既定が変わったものとして読まれる。
    /// 空でも読める。必須にすると既存の `.suikou/profile.toml` が読めなくなるためである。
    #[serde(default)]
    pub reason: String,
    /// 出さない指標の名前。閾値を消して黙らせる。
    #[serde(default)]
    pub disable: Vec<String>,
    /// 書いた欄だけを差し替える。
    #[serde(default)]
    pub thresholds: BTreeMap<String, ThresholdPatch>,
    /// ドキュメントタイプごとの調整。組み込みのドキュメントタイプの調整に重ねる。
    ///
    /// 入り口の README と参照の文書で硬さが違うという判断を、
    /// ドキュメントタイプごとにプロジェクトの側で決められるようにするために置く。
    #[serde(default)]
    pub doctype: BTreeMap<String, DoctypeAdjust>,
}

/// 閾値の一部だけを差し替えるための形。書かなかった欄は組み込みのままとする。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ThresholdPatch {
    pub value: Option<f64>,
    pub direction: Option<Direction>,
    pub severity: Option<Severity>,
    pub guidance: Option<String>,
}

impl Profile {
    /// 上書きを重ねる。知らない指標名はそのまま足す。
    ///
    /// 足せるようにしてあるのは、組み込みが閾値を持たない指標
    /// （`ja.kanji_ratio` など）をプロジェクトが有効にできるようにするためである。
    /// ただし `value` と `direction` の両方が無い新しい指標は足さない。
    /// 片方だけでは判定できず、黙って無視するより気付ける形にする。
    pub fn apply(&mut self, ov: &ProfileOverride) -> Result<(), String> {
        for (metric, patch) in &ov.thresholds {
            match self.thresholds.get_mut(metric) {
                Some(t) => {
                    if let Some(v) = patch.value {
                        t.value = v;
                    }
                    if let Some(d) = patch.direction {
                        t.direction = d;
                    }
                    if let Some(s) = patch.severity {
                        t.severity = s;
                    }
                    if let Some(g) = &patch.guidance {
                        t.guidance = g.clone();
                    }
                }
                None => {
                    let (Some(value), Some(direction)) = (patch.value, patch.direction) else {
                        return Err(format!(
                            "{metric} は組み込みに閾値が無い。足すには value と direction の両方が要る"
                        ));
                    };
                    self.thresholds.insert(
                        metric.clone(),
                        Threshold {
                            value,
                            direction,
                            severity: patch.severity.unwrap_or(Severity::Info),
                            guidance: patch.guidance.clone().unwrap_or_default(),
                        },
                    );
                }
            }
        }
        for metric in &ov.disable {
            self.thresholds.remove(metric);
        }
        Ok(())
    }

    /// ドキュメントタイプごとの調整を重ねた複製を返す。黙らせる規則の一覧も返す。
    ///
    /// 重ねる順序は、組み込みのドキュメントタイプの調整、利用者の全体の上書き、利用者のドキュメントタイプの調整とする。
    /// 利用者が書いたものが常に後に来る。
    /// 組み込みの調整を利用者が戻せない形にすると、実測と合わない現場で逃げ道が無くなる。
    pub fn for_doctype(&self, doctype: &str, ov: Option<&ProfileOverride>) -> (Self, Vec<String>) {
        let mut out = self.clone();
        let mut silenced = Vec::new();

        // 組み込みのドキュメントタイプの調整。
        if let Some(a) = self.doctype.get(doctype) {
            out.absorb(a, &mut silenced);
        }
        if let Some(ov) = ov {
            // 利用者の全体の上書きは、呼ぶ側が既に当てている場合もある。
            // ここではドキュメントタイプの調整だけを当てる。二重に当てても結果は同じになる。
            if let Some(a) = ov.doctype.get(doctype) {
                out.absorb(a, &mut silenced);
            }
        }
        silenced.sort_unstable();
        silenced.dedup();
        (out, silenced)
    }

    fn absorb(&mut self, a: &DoctypeAdjust, silenced: &mut Vec<String>) {
        for (metric, patch) in &a.thresholds {
            if let Some(t) = self.thresholds.get_mut(metric) {
                if let Some(v) = patch.value {
                    t.value = v;
                }
                if let Some(d) = patch.direction {
                    t.direction = d;
                }
                if let Some(sv) = patch.severity {
                    t.severity = sv;
                }
                if let Some(g) = &patch.guidance {
                    t.guidance = g.clone();
                }
            }
            // 組み込みに無い指標はドキュメントタイプの調整では足さない。
            // 足すのは全体の上書きの役目とする。ドキュメントタイプごとに別の指標が現れると追えなくなる。
        }
        for metric in &a.disable {
            self.thresholds.remove(metric);
        }
        silenced.extend(a.rules.iter().cloned());
    }

    pub fn builtin(name: &str) -> Option<Self> {
        let src = match name {
            "oss" => include_str!("../profiles/oss.toml"),
            "service" => include_str!("../profiles/service.toml"),
            _ => return None,
        };
        toml::from_str(src).ok()
    }
}

#[cfg(test)]
mod override_tests {
    use super::*;

    // 章タイトルが手順の一歩や作業の項目になるドキュメントタイプでは、用言止めが正しい形である。
    #[test]
    fn heading_form_is_silenced_for_howto_and_log_in_both_profiles() {
        for p in ["oss", "service"] {
            let profile = Profile::builtin(p).unwrap();
            for name in ["howto", "log", "skill"] {
                let (_, silenced) = profile.for_doctype(name, None);
                assert!(
                    silenced.contains(&"structure/heading-form".to_string()),
                    "{p}/{name} で黙らせていない: {silenced:?}"
                );
            }
        }
    }

    // 設計文書と仕様書では、節を番号で参照するため、見出しの番号を報告しない。
    #[test]
    fn numbered_headings_are_allowed_for_design_in_both_profiles() {
        for p in ["oss", "service"] {
            let profile = Profile::builtin(p).unwrap();
            let (_, silenced) = profile.for_doctype("design", None);
            assert!(
                silenced.contains(&"maint/numbered-heading".to_string()),
                "{p}: {silenced:?}"
            );
            let (_, silenced) = profile.for_doctype("howto", None);
            assert!(!silenced.contains(&"maint/numbered-heading".to_string()));
        }
    }

    // コラムは気軽な記事であり、章タイトルの形と和語の文体を問わない。
    // Qiita の記事 2,158 件で、どちらも基準の 10% を大きく超えて発火する。
    // 語彙の多様性だけを既定より緩める。ほかの指標は既定の値で足りる。
    #[test]
    fn the_column_doctype_silences_the_heading_form_and_the_register_rule() {
        for p in ["oss", "service"] {
            let profile = Profile::builtin(p).unwrap();
            let (adjusted, silenced) = profile.for_doctype("column", None);
            for rule in ["structure/heading-form", "register/rare-wago"] {
                assert!(
                    silenced.contains(&rule.to_string()),
                    "{p}: {rule} を黙らせていない"
                );
            }
            assert_eq!(adjusted.thresholds["ja.mattr100"].value, 0.66);
            assert_eq!(adjusted.thresholds["en.mattr100"].value, 0.76);
            // 英語の記事では、地の文の比率が人間と AI を分けない。
            assert!(
                !adjusted.thresholds.contains_key("en.prose_ratio"),
                "{p}: en.prose_ratio が残っている"
            );
            for metric in ["ja.demonstrative_per_1k", "ja.list_ratio", "ja.prose_ratio"] {
                assert_eq!(
                    adjusted.thresholds[metric].value, profile.thresholds[metric].value,
                    "{p}: {metric} がデフォルトと違う"
                );
            }
        }
    }

    // 日本語の既定の閾値は、2022-11-30 より前の教材 166 件と製品の文書 151 件の分布から決めた。
    #[test]
    fn the_japanese_defaults_follow_the_pre_llm_documents() {
        for p in ["oss", "service"] {
            let profile = Profile::builtin(p).unwrap();
            assert_eq!(profile.thresholds["ja.mattr100"].value, 0.62, "{p}");
            assert_eq!(
                profile.thresholds["ja.demonstrative_per_1k"].value, 1.5,
                "{p}"
            );
            assert_eq!(profile.thresholds["ja.prose_ratio"].value, 0.65, "{p}");
            assert_eq!(profile.thresholds["ja.list_ratio"].value, 0.35, "{p}");
        }
    }

    // 日本語の README では、箇条書きの比率と指示詞の密度が人間と AI を分けない。
    // 2022-11-30 より前の README 201 件での発火率は 59.2% と 32.8% である。
    #[test]
    fn the_readme_doctype_drops_the_list_ratio_and_the_demonstrative_density() {
        for p in ["oss", "service"] {
            let profile = Profile::builtin(p).unwrap();
            let (adjusted, _) = profile.for_doctype("readme", None);
            for metric in ["ja.list_ratio", "ja.demonstrative_per_1k"] {
                assert!(
                    !adjusted.thresholds.contains_key(metric),
                    "{p}: {metric} が残っている"
                );
            }
        }
    }

    // `decision` は除外しない。公開 ADR は決定文を第1階層の標題に置き、
    // `structure::sections` がそれを外すため、判定対象は体言止めの節名になる。
    #[test]
    fn heading_form_stays_on_for_reference_design_and_decision() {
        for p in ["oss", "service"] {
            let profile = Profile::builtin(p).unwrap();
            for name in ["reference", "design", "decision"] {
                let (_, silenced) = profile.for_doctype(name, None);
                assert!(
                    !silenced.contains(&"structure/heading-form".to_string()),
                    "{p}/{name}"
                );
            }
        }
    }

    fn oss() -> Profile {
        Profile::builtin("oss").unwrap()
    }

    fn parse(src: &str) -> ProfileOverride {
        toml::from_str(src).unwrap()
    }

    // 緩和の経緯を残せる。CLAUDE.md は閾値を緩めた判断を記録することを求めている。
    #[test]
    fn a_project_override_carries_its_reason() {
        let ov = parse(
            "reason = \"neon の文体を採用した。経緯は D-51 にある\"\n\
             [thresholds.\"ja.renyo_per_1k\"]\nvalue = 9.36\n",
        );
        assert_eq!(ov.reason, "neon の文体を採用した。経緯は D-51 にある");
    }

    // 空のまま緩和できることは承知の上で許す。
    // 必須にすると、既存の `.suikou/profile.toml` が読めなくなる。
    // 経緯を残す要求は、ツールではなく CLAUDE.md が担う。
    #[test]
    fn an_override_without_a_reason_still_loads() {
        let ov = parse("[thresholds.\"ja.renyo_per_1k\"]\nvalue = 9.36\n");
        assert!(ov.reason.is_empty());
    }

    // value と direction の両方を書いて指標名を誤記した場合は、
    // 既存の閾値が緩まないまま、新しい閾値が足される。
    // value だけを書いた誤記は `apply` がエラーにする。
    // そちらは `a_new_metric_without_a_direction_is_an_error` が固定している。
    #[test]
    fn an_unknown_metric_name_is_added_rather_than_ignored() {
        let mut p = oss();
        let before = p.thresholds["ja.renyo_per_1k"].value;
        p.apply(&parse(
            "[thresholds.\"ja.renyo_per1k\"]\nvalue = 9.36\ndirection = \"above\"\n",
        ))
        .unwrap();
        assert_eq!(p.thresholds["ja.renyo_per_1k"].value, before);
        assert!(p.thresholds.contains_key("ja.renyo_per1k"));
    }

    // 書いた欄だけが変わる。残りは組み込みのままとする。
    #[test]
    fn a_patch_replaces_only_the_fields_it_names() {
        let mut p = oss();
        let before = p.thresholds["ja.kango_ratio"].clone();
        p.apply(&parse("[thresholds.\"ja.kango_ratio\"]\nvalue = 0.55\n"))
            .unwrap();
        let after = &p.thresholds["ja.kango_ratio"];
        assert_eq!(after.value, 0.55);
        assert_eq!(after.direction, before.direction);
        assert_eq!(after.severity, before.severity);
        assert_eq!(after.guidance, before.guidance);
    }

    #[test]
    fn a_patch_can_raise_the_severity() {
        let mut p = oss();
        p.apply(&parse(
            "[thresholds.\"ja.kango_ratio\"]\nseverity = \"warning\"\n",
        ))
        .unwrap();
        assert_eq!(p.thresholds["ja.kango_ratio"].severity, Severity::Warning);
    }

    // 漢語率を黙らせられる。割合を重く見すぎないための出口である。
    #[test]
    fn disable_removes_the_threshold() {
        let mut p = oss();
        p.apply(&parse("disable = [\"ja.kango_ratio\"]\n")).unwrap();
        assert!(!p.thresholds.contains_key("ja.kango_ratio"));
    }

    // 組み込みが閾値を持たない指標を、プロジェクトが有効にできる。
    #[test]
    fn a_new_metric_can_be_added() {
        let mut p = oss();
        assert!(!p.thresholds.contains_key("ja.kanji_ratio"));
        p.apply(&parse(
            "[thresholds.\"ja.kanji_ratio\"]\nvalue = 0.40\ndirection = \"above\"\n",
        ))
        .unwrap();
        let t = &p.thresholds["ja.kanji_ratio"];
        assert_eq!(t.value, 0.40);
        assert_eq!(t.severity, Severity::Info);
    }

    // 片方だけでは判定できない。黙って無視せず落とす。
    #[test]
    fn a_new_metric_without_a_direction_is_an_error() {
        let mut p = oss();
        let err = p
            .apply(&parse("[thresholds.\"ja.kanji_ratio\"]\nvalue = 0.40\n"))
            .unwrap_err();
        assert!(err.contains("ja.kanji_ratio"), "{err}");
    }

    #[test]
    fn an_empty_override_changes_nothing() {
        let mut p = oss();
        let before = p.thresholds.len();
        p.apply(&ProfileOverride::default()).unwrap();
        assert_eq!(p.thresholds.len(), before);
    }

    // 上書きと disable を同じファイルに書いた場合、disable が後に効く。
    #[test]
    fn disable_wins_over_a_patch_for_the_same_metric() {
        let mut p = oss();
        p.apply(&parse(
            "disable = [\"ja.kango_ratio\"]\n\n[thresholds.\"ja.kango_ratio\"]\nvalue = 0.9\n",
        ))
        .unwrap();
        assert!(!p.thresholds.contains_key("ja.kango_ratio"));
    }

    // ドキュメントタイプごとの調整。入り口と参照で硬さが違うという判断を、ドキュメントタイプで表す。
    #[test]
    fn a_doctype_adjustment_changes_only_that_doctype() {
        let base = Profile::builtin("oss").unwrap();
        let before = base.thresholds["en.mattr100"].value;
        let (readme, _) = base.for_doctype("readme", None);
        let (reference, _) = base.for_doctype("reference", None);
        assert!(readme.thresholds["en.mattr100"].value > before);
        assert_eq!(reference.thresholds["en.mattr100"].value, before);
    }

    // 較正できない指標は、ドキュメントタイプごとに除外できる。
    // ADR 190件で `en.prose_ratio` の較正値が値域の外に出たため `decision` で外した。
    #[test]
    fn a_doctype_adjustment_can_remove_a_metric() {
        let base = Profile::builtin("oss").unwrap();
        assert!(base.thresholds.contains_key("en.prose_ratio"));
        let (decision, _) = base.for_doctype("decision", None);
        assert!(!decision.thresholds.contains_key("en.prose_ratio"));
        // ほかのドキュメントタイプからは消えない。
        let (reference, _) = base.for_doctype("reference", None);
        assert!(reference.thresholds.contains_key("en.prose_ratio"));
    }

    // 比喩の標識はドキュメントタイプごとに外さない。語数の門で制御する。
    // どのドキュメントタイプでも閾値は残り、語数が足りない文書で比べないだけである。
    #[test]
    fn the_simile_metric_is_not_removed_by_any_doctype() {
        let base = Profile::builtin("oss").unwrap();
        for dt in ["readme", "design", "decision", "reference", "howto", "log"] {
            let (p, _) = base.for_doctype(dt, None);
            assert!(
                p.thresholds.contains_key("en.simile_marker_per_1k"),
                "{dt} から消えている"
            );
        }
    }

    #[test]
    fn an_unknown_doctype_leaves_the_profile_alone() {
        let base = Profile::builtin("oss").unwrap();
        let (same, silenced) = base.for_doctype("no-such-type", None);
        assert_eq!(same.thresholds.len(), base.thresholds.len());
        assert!(silenced.is_empty());
    }

    #[test]
    fn a_project_can_silence_a_rule_for_one_doctype() {
        let base = Profile::builtin("oss").unwrap();
        let ov: ProfileOverride = toml::from_str(
            r#"
            [doctype.readme]
            reason = "入り口は箇条書きが主になる"
            rules = ["structure/long-paragraph"]
            "#,
        )
        .unwrap();
        let (_, silenced) = base.for_doctype("readme", Some(&ov));
        assert!(silenced.iter().any(|r| r == "structure/long-paragraph"));
        let (_, builtin_only) = base.for_doctype("readme", None);
        assert!(!builtin_only.iter().any(|r| r == "structure/long-paragraph"));
        // ほかのドキュメントタイプには及ばない。
        let (_, none) = base.for_doctype("reference", Some(&ov));
        assert!(none.is_empty());
    }

    #[test]
    fn a_project_override_wins_over_the_builtin_doctype_adjustment() {
        let base = Profile::builtin("oss").unwrap();
        let ov: ProfileOverride = toml::from_str(
            r#"
            [doctype.readme.thresholds."en.mattr100"]
            value = 0.95
            "#,
        )
        .unwrap();
        let (readme, _) = base.for_doctype("readme", Some(&ov));
        assert_eq!(readme.thresholds["en.mattr100"].value, 0.95);
    }

    // 組み込みの調整は理由を持つ。緩めた判断を後から読めるようにするためである。
    #[test]
    fn every_builtin_doctype_adjustment_records_a_reason() {
        for name in ["oss", "service"] {
            let p = Profile::builtin(name).unwrap();
            for (dt, a) in &p.doctype {
                assert!(!a.reason.is_empty(), "{name} の {dt} に理由が無い");
            }
        }
    }

    // ドキュメントタイプの調整では指標を足せない。足すのは全体の上書きの役目とする。
    #[test]
    fn a_doctype_adjustment_does_not_add_a_metric() {
        let base = Profile::builtin("oss").unwrap();
        let ov: ProfileOverride = toml::from_str(
            r#"
            [doctype.readme.thresholds."en.no_such_metric"]
            value = 1.0
            direction = "above"
            "#,
        )
        .unwrap();
        let (readme, _) = base.for_doctype("readme", Some(&ov));
        assert!(!readme.thresholds.contains_key("en.no_such_metric"));
    }

    #[test]
    fn a_readme_and_a_column_do_not_report_time_dependent_words() {
        for profile_name in ["oss", "service"] {
            let profile = Profile::builtin(profile_name).unwrap();
            for doctype in ["readme", "column"] {
                let (_, silenced) = profile.for_doctype(doctype, None);
                assert!(
                    silenced.iter().any(|r| r == "maint/time-dependent"),
                    "{profile_name} {doctype}"
                );
            }
            let (_, silenced) = profile.for_doctype("design", None);
            assert!(!silenced.iter().any(|r| r == "maint/time-dependent"));
        }
    }
}
