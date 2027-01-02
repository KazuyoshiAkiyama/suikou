use crate::report::Report;

const ENGLISH_BY_JAPANESE: &[(&str, &str)] = &[
    (
        "用語集の表記と違う。示した形に寄せる",
        "The wording differs from the glossary. Use the form shown",
    ),
    (
        "定義した名前を別の語で呼んでいる。定義した名前に戻す",
        "A defined name is called by another word. Use the defined name",
    ),
    (
        "同じ単語の表記が文書の中で混在している。多い方の表記に統一する",
        "One word is spelled in more than one way in the document. Use the more frequent spelling",
    ),
    (
        "地の文に項目数を書いている。項目を増減すると本文が合わなくなる",
        "The prose states the number of items. The text breaks when an item is added or removed",
    ),
    (
        "箇条書きの導入文が項目と文法的に結合している。項目を増減すると壊れる",
        "The sentence before the list is grammatically joined to the items. It breaks when an item is added or removed",
    ),
    (
        "箇条書きの項目に手動で番号を書いている",
        "List items are numbered by hand",
    ),
    (
        "見出しに節の連番がある。節を増減すると振り直しが要る",
        "Headings carry section numbers. They must be renumbered when a section is added or removed",
    ),
    (
        "1つの文に同じ単位の数値が3個以上ある。読者に覚えてほしい値だけを文に残して、ほかの値は表に移す",
        "One sentence holds three or more values of one unit. Keep the values the reader should remember in the sentence and move the others to a table",
    ),
    (
        "見出しの節の番号が連続していない。番号を振り直す",
        "Section numbers in the headings are not consecutive. Renumber the sections",
    ),
    (
        "参照している番号の節が文書に無い。参照を修正する",
        "A reference names a section number that the document does not have. Correct the reference",
    ),
    (
        "同じ箇条書きの中で項目の末尾の形が揃っていない",
        "Items in one list do not end in the same form",
    ),
    (
        "時点に依存する語を使っている。文書が古びる",
        "A word depends on the time of writing. The document goes out of date",
    ),
    (
        "列挙が「など」で終わっている。網羅的でないことは導入文で示す",
        "The list ends with \"etc.\". Say in the sentence before the list that it is not exhaustive",
    ),
    (
        "プロの技術文書ではカタカナ語の方が優勢である。示した語に置き換える",
        "Professional technical documents prefer the katakana word. Replace with the word shown",
    ),
    (
        "プロの技術文書で使われない和語を繰り返し使っている。硬い文体に直す",
        "A native Japanese word that professional technical documents do not use is repeated. Use the formal register",
    ),
    (
        "末端の節に本文が無い。節を書くか、見出しを消す",
        "A leaf section has no body. Write the section or remove the heading",
    ),
    (
        "章タイトルが用言で終わっている。体言止めの名詞句にする",
        "A chapter title ends with a predicate. Make it a noun phrase",
    ),
    (
        "一般論から始めている。主題を主語にして、何であるかから書く",
        "The document opens with a generality. Make the subject the grammatical subject and say what it is",
    ),
    (
        "書き手の経緯から始めている。読み手に要るのは経緯ではなく主題である",
        "The document opens with the author's history. The reader needs the subject, not the history",
    ),
    (
        "文書の目的を宣言している。目的ではなく主題を述べる",
        "The document declares its purpose. State the subject, not the purpose",
    ),
    (
        "段落が長い。一段落に一つの主張だけを置く",
        "A paragraph is long. Put one claim in one paragraph",
    ),
    (
        "このドキュメントタイプの文書に要る節が無い",
        "A section that this document type requires is missing",
    ),
    (
        "節の順序が推奨する順序と違う",
        "The sections are not in the recommended order",
    ),
    (
        "承認したプロットと構成が違う。プロットを直すか、本文を直す",
        "The structure differs from the approved outline. Fix the outline or the body",
    ),
    (
        "試した案を述べている。読み手に要るのは結果だけである。経緯は決定の記録へ移す",
        "The text describes an attempt. The reader needs only the result. Move the history to the decision record",
    ),
    (
        "作業の途中で判明したことを述べている。読み手に向けた結論に書き換える",
        "The text describes something found during the work. Rewrite it as a conclusion for the reader",
    ),
    (
        "作業の段階を述べている。読み手が使えるかどうかを書く",
        "The text describes the stage of the work. Say whether the reader can use it",
    ),
    (
        "以前の状態を述べている。読み手に行き先が要るなら版と移行先を示す",
        "The text describes a former state. If the reader needs a destination, give the version and what to migrate to",
    ),
    (
        "同じ対象は同じ語で呼ぶ。言い換えを止める",
        "Use the same word for the same thing. Stop varying the vocabulary",
    ),
    (
        "箇条書きに分解した内容を地の文に戻す。順序のある手順と段階は、番号付きリストのまま残す",
        "Move content out of bullet lists back into prose. Keep sequential steps and phases as a numbered list",
    ),
    (
        "主題が前の文と繋がらない文を減らす。主題を省略するか、前の文の単語で受ける",
        "Reduce sentences whose topic does not connect to the previous sentence. Omit the topic or take it from a word in the previous sentence",
    ),
    (
        "「〜し、」で繋いだ節を分割するか「〜して、」に変える",
        "Split clauses joined with the continuative form 「〜し、」 or change it to 「〜して、」",
    ),
    (
        "連用中止を減らす。文を分割した場合は、従属節か関係を示す単語で文と文の関係を補う",
        "Reduce continuative-form clause chains. After splitting a sentence, restore the relation between the sentences with a subordinate clause or a connective",
    ),
    (
        "段落間の接続に指示詞を使い、名詞の再掲を減らす",
        "Connect paragraphs with demonstratives and repeat fewer nouns",
    ),
    (
        "箇条書きを地の文に戻す。順序のある手順と段階は、番号付きリストのまま残す",
        "Turn bullet lists back into prose. Keep sequential steps and phases as a numbered list",
    ),
    (
        "漢語の名詞化を「〜すること」等の和語表現に戻す",
        "Turn Sino-Japanese nominalizations back into native forms such as 「〜すること」",
    ),
    (
        "和語の動詞を、同じ意味の漢語の動詞へ置換する（選ぶ→選択する、使う→使用する、確かめる→確認する）。値が閾値を下回れば十分であり、それ以上は置換しない。漢語の動詞にすると意味が変わる動詞と、不自然になる動詞は置換しない",
        "Replace native Japanese verbs with Sino-Japanese verbs of the same meaning (選ぶ→選択する, 使う→使用する, 確かめる→確認する). It is enough for the value to fall below the threshold; do not replace further. Do not replace a verb when the Sino-Japanese verb changes the meaning or reads unnaturally",
    ),
    (
        "定着したカタカナ語を使う。和語の動詞に置き換えてはならない",
        "Use established katakana words. Do not replace with native Japanese verbs",
    ),
];

pub fn english_of(japanese: &str) -> Option<&'static str> {
    ENGLISH_BY_JAPANESE
        .iter()
        .find(|(ja, _)| *ja == japanese)
        .map(|(_, en)| *en)
}

impl Report {
    pub fn into_english(mut self) -> Report {
        for finding in &mut self.local {
            if let Some(english) = english_of(&finding.message) {
                finding.message = english.to_string();
            }
        }
        for metric in &mut self.document {
            if let Some(english) = english_of(&metric.guidance) {
                metric.guidance = english.to_string();
            }
        }
        self.headings_in_english = true;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::Profile;
    use crate::report::{Direction, DocumentMetric, LocalFinding, Position, Severity};

    fn has_japanese(text: &str) -> bool {
        text.chars()
            .any(|c| ('ぁ'..='ん').contains(&c) || ('一'..='鿿').contains(&c))
    }

    #[test]
    fn an_english_report_has_english_headings_messages_and_guidance() {
        let (message, english_message) = ENGLISH_BY_JAPANESE[0];
        let (guidance, english_guidance) = ENGLISH_BY_JAPANESE[1];
        let report = Report {
            document: vec![DocumentMetric {
                metric: "ja.mattr100".into(),
                value: 0.5,
                threshold: 0.6,
                direction: Direction::Below,
                severity: Severity::Warning,
                guidance: guidance.into(),
            }],
            local: vec![LocalFinding {
                rule_id: "maint/manual-number".into(),
                severity: Severity::Warning,
                message: message.into(),
                positions: vec![Position {
                    line: 3,
                    column: 1,
                    text: "1. first".into(),
                }],
                truncated: 2,
            }],
            ..Report::default()
        };
        let markdown = report.into_english().to_markdown();
        assert!(!has_japanese(&markdown), "{markdown}");
        assert!(markdown.contains("## Rewriting policy"));
        assert!(markdown.contains("## Places to fix"));
        assert!(markdown.contains(english_guidance));
        assert!(markdown.contains(&format!("{english_message} — maint/manual-number (3)")));
        assert!(markdown.contains("- 2 more"));
    }

    #[test]
    fn a_message_without_a_translation_is_kept_as_written() {
        let report = Report {
            local: vec![LocalFinding {
                rule_id: "project/custom".into(),
                severity: Severity::Info,
                message: "利用者が書いた説明".into(),
                positions: Vec::new(),
                truncated: 0,
            }],
            ..Report::default()
        };
        assert_eq!(report.into_english().local[0].message, "利用者が書いた説明");
    }

    #[test]
    fn every_guidance_of_the_built_in_profiles_has_an_english_form() {
        for source in [
            include_str!("../profiles/oss.toml"),
            include_str!("../profiles/service.toml"),
        ] {
            let profile: Profile = toml::from_str(source).unwrap();
            for (metric, threshold) in &profile.thresholds {
                assert!(
                    !has_japanese(&threshold.guidance) || english_of(&threshold.guidance).is_some(),
                    "{metric}: {}",
                    threshold.guidance
                );
            }
        }
    }
}
