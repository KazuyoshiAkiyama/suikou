use crate::tokenizer::Token;

pub const MIN_TABLE_VERBS_FOR_RATIO: usize = 20;

const WAGO_VERB_LEMMAS: [&str; 42] = [
    "選ぶ",
    "送る",
    "変える",
    "直す",
    "消す",
    "作る",
    "決める",
    "使う",
    "確かめる",
    "足す",
    "残す",
    "止める",
    "止まる",
    "分ける",
    "比べる",
    "揃える",
    "数える",
    "作り直す",
    "動かす",
    "移す",
    "待つ",
    "保つ",
    "描く",
    "戻す",
    "違う",
    "変わる",
    "入れる",
    "纏める",
    "まとめる",
    "出る",
    "外す",
    "届く",
    "落ちる",
    "引き継ぐ",
    "差し替える",
    "壊れる",
    "使い回す",
    "組み立てる",
    "起きる",
    "回す",
    "消える",
    "進める",
];

const KANGO_VERB_STEMS: [&str; 41] = [
    "選択",
    "送信",
    "変更",
    "修正",
    "削除",
    "作成",
    "決定",
    "使用",
    "利用",
    "確認",
    "追加",
    "保持",
    "停止",
    "分割",
    "比較",
    "統一",
    "集計",
    "カウント",
    "実行",
    "移動",
    "待機",
    "維持",
    "描画",
    "復元",
    "変化",
    "挿入",
    "集約",
    "統合",
    "出力",
    "表示",
    "除外",
    "解除",
    "到達",
    "失敗",
    "継承",
    "置換",
    "破損",
    "構築",
    "発生",
    "実施",
    "再利用",
];

const KANGO_VERB_LEMMAS: [&str; 1] = ["異なる"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TableVerbCounts {
    pub wago: usize,
    pub kango: usize,
}

impl TableVerbCounts {
    pub fn wago_ratio(&self) -> Option<f64> {
        let total = self.wago + self.kango;
        (total >= MIN_TABLE_VERBS_FOR_RATIO).then(|| self.wago as f64 / total as f64)
    }
}

pub fn count_table_verbs(tokens: &[Token]) -> TableVerbCounts {
    let mut counts = TableVerbCounts::default();
    for (i, token) in tokens.iter().enumerate() {
        if token.pos1 == "動詞" {
            if WAGO_VERB_LEMMAS.contains(&token.lemma) {
                counts.wago += 1;
            } else if KANGO_VERB_LEMMAS.contains(&token.lemma) {
                counts.kango += 1;
            }
            continue;
        }
        let followed_by_suru = tokens
            .get(i + 1)
            .is_some_and(|next| next.pos1 == "動詞" && next.pos2 == "非自立可能");
        if followed_by_suru && KANGO_VERB_STEMS.contains(&token.surface.as_str()) {
            counts.kango += 1;
        }
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokenizer::{FakeMorphology, Morphology};

    fn morph() -> FakeMorphology {
        FakeMorphology::from_spec(
            "値|名詞|普通名詞||和 を|助詞|格助詞||和 の|助詞|格助詞||和 。|補助記号|句点|| \
             選ぶ|動詞|一般|終止形-一般|和 選択|名詞|普通名詞||漢 \
             する|動詞|非自立可能|終止形-一般|和",
        )
    }

    #[test]
    fn a_wago_verb_and_a_kango_verb_of_the_table_are_counted_separately() {
        let tokens = morph().tokenize("値を選ぶ。値を選択する。値を選択する。");
        assert_eq!(
            count_table_verbs(&tokens),
            TableVerbCounts { wago: 1, kango: 2 }
        );
    }

    #[test]
    fn a_kango_noun_that_is_not_used_as_a_verb_is_not_counted() {
        let tokens = morph().tokenize("値の選択。");
        assert_eq!(count_table_verbs(&tokens), TableVerbCounts::default());
    }

    #[test]
    fn the_ratio_is_withheld_below_the_minimum_number_of_table_verbs() {
        let few = TableVerbCounts { wago: 19, kango: 0 };
        assert_eq!(few.wago_ratio(), None);
        let enough = TableVerbCounts { wago: 15, kango: 5 };
        assert_eq!(enough.wago_ratio(), Some(0.75));
    }
}
