//! 日本語の文書指標。UniDic の語種と活用形を使う。
//! IPADIC では語種も活用形も得られないため、辞書は UniDic 系に限る。

use crate::markdown::{count_chars, is_japanese_char, is_kanji, split_sentences_ja};
use crate::metrics::{mattr, per_1k, MATTR_WINDOW};
use crate::tokenizer::{Morphology, Token};
use serde::Serialize;

/// AI はこれらを避け、漢語の名詞化に置き換える傾向がある。
pub const KEISHIKI_MEISHI: &[&str] = &["こと", "もの", "ため", "よう", "点", "場合"];

pub const DEMONSTRATIVES: &[&str] = &[
    "これ",
    "それ",
    "この",
    "その",
    "これら",
    "それら",
    "こちら",
    "そちら",
    "ここ",
    "そこ",
];

/// 指示詞と形式名詞の密度を判定するために必要な本文の字数。
///
/// どちらも密度に下限を当てる指標であり、短い文書では分解能が無い。1,000字の文書では、
/// 該当する単語1件の増減で値が 1.0 動く。閾値は 2.5 と 5.0 である。
///
/// 人間が書いたコーパス（`corpus/cache/pro_ja` の 798 文書）でも、この境を下回ると
/// 過半の文書で発火する。計測は `research/shortdoc/metric_by_length.py` で行った。
///
/// | 本文の字数 | 指示詞 | 形式名詞 |
/// |---|---|---|
/// | 0 から 499 | 70.0% | 72.6% |
/// | 500 から 999 | 51.6% | 58.2% |
/// | 1,000 から 1,999 | 47.1% | 39.3% |
/// | 2,000 から 3,999 | 34.4% | 36.2% |
/// | 4,000 以上 | 20.0% | 32.4% |
///
/// 経緯は D-70 と D-71 にある。
pub const MIN_CHARS_FOR_DENSITY: usize = 1000;

/// テ形接続の分母がこれを下回る文書では比を計算しない。
pub const MIN_TE_FOR_RATIO: f64 = 0.05;

#[derive(Debug, Clone, Default, Serialize)]
pub struct JaMetrics {
    pub mattr100: f64,
    pub tokens: usize,
    /// D3。人間は 2.0 前後、AI は 3.6 から 15.9。最も強く分離する。
    /// 分母が小さすぎる場合は None。
    pub renyo_te_ratio: Option<f64>,
    pub renyo_per_1k: f64,
    pub te_per_1k: f64,
    /// D5。AI は人間より少ない。欠落の指摘になる。
    pub keishiki_meishi_per_1k: f64,
    /// D6。AI は人間より少ない。日本語のゼロ照応と関係する。
    pub demonstrative_per_1k: f64,
    /// D7。自立語のうち語種が漢であるものの割合。
    pub kango_ratio: f64,
    pub kanji_ratio: f64,
    pub wago_verb_ratio: Option<f64>,
    pub sentences: usize,
    pub prose_chars: usize,
    /// 密度の分母に使う本文の字数。
    pub body_chars: usize,
}

/// 主題が直前の文と繋がらない文の比率。段落の2文目以降を母数とする。
///
/// Centering Theory は、結束した文章では隣り合う文が同じ対象へ焦点を保つとした。
/// 日本語では主題を係助詞が示し、継続する主題は省略される。主題を立てたうえで
/// その単語が直前の文に無い場合を、焦点の急な転換として数える。
///
/// 人間の文書 590 件の中央は 29.0% から 31.2%、AI の文書 56 件の中央は 40.5% である。
/// 主題を省略した文は数えない。省略は主題の引き継ぎであり、転換ではない。
///
/// `min` は母数の下限である。段落の2文目以降がこれに満たない文書では算出しない。
/// 短い文書では比率が数件で跳ねる。
/// 1文として数える最小の形態素数。これに満たない断片は数えない。
const MIN_TOKENS_PER_SENTENCE: usize = 5;

/// 主題の移り方を算出するために必要な、段落の2文目以降の数。
///
/// 人間の文書 590 件を測った際の下限である。これを下回る文書では、
/// 数件の違いで比率が跳ねる。
pub const MIN_SENTENCES_FOR_TOPIC: usize = 20;

pub fn topic_shift_ratio(
    paragraphs: &[(usize, String)],
    morph: &dyn Morphology,
    min: usize,
) -> Option<f64> {
    let mut later = 0usize;
    let mut shifted = 0usize;
    for (_, par) in paragraphs {
        let sentences = crate::markdown::split_sentences_ja(par);
        let mut prev: Option<(Option<String>, Vec<String>)> = None;
        for s in &sentences {
            let toks = morph.tokenize(s);
            // 短い断片は数えない。ただし前の文の記憶は保つ。
            if toks.len() < MIN_TOKENS_PER_SENTENCE {
                continue;
            }
            let topic = topic_of(&toks);
            let content: Vec<String> = toks
                .iter()
                .filter(|t| matches!(t.pos1, "名詞" | "動詞" | "形容詞"))
                .map(|t| t.surface.clone())
                .collect();
            if let Some((_, prev_content)) = &prev {
                later += 1;
                if let Some(t) = &topic {
                    if t != POINTS_BACK && !linked(t, prev_content) {
                        shifted += 1;
                    }
                }
            }
            prev = Some((topic, content));
        }
    }
    if later < min {
        return None;
    }
    Some(shifted as f64 / later as f64)
}

/// 主題の核にならない名詞。条件や時を示す節の末尾に立つ。
///
/// `判断した場合は` の `場合` は、文の主題ではなく従属節の末尾である。
/// これを主題として数えると、条件節を持つ文がすべて転換になる。
const FORMAL_HEAD: &[&str] = &[
    "場合", "とき", "時", "際", "ため", "こと", "もの", "よう", "点", "ほう", "方", "うえ", "上",
];

/// それ自体が前を指す単語。繋がっているとみなす。
const ANAPHORIC: &[&str] = &[
    "これ",
    "それ",
    "この",
    "その",
    "これら",
    "それら",
    "前者",
    "後者",
    "同",
    "本",
];

/// 主題が前を指していることを示す印。
const POINTS_BACK: &str = "\u{1}back";

/// 文の中で最初の係助詞の直前にある名詞句を返す。
fn topic_of(toks: &[Token]) -> Option<String> {
    let at = toks
        .iter()
        .position(|t| t.pos2 == "係助詞" && matches!(t.surface.as_str(), "は" | "も"))?;
    let mut parts: Vec<&str> = Vec::new();
    let mut before = at;
    for t in toks[..at].iter().rev() {
        let joins = matches!(t.pos1, "名詞" | "接尾辞" | "接頭辞")
            || (t.pos2 == "格助詞" && t.surface == "の" && !parts.is_empty());
        if !joins {
            break;
        }
        parts.push(&t.surface);
        before -= 1;
    }
    let head = *parts.first()?;
    if FORMAL_HEAD.contains(&head) {
        return None;
    }
    // 接尾辞だけが残った場合は主題にしない。`適切さは` の `さ` が当たる。
    // 語句が2つ以上あるなら、末尾が1文字でも名詞句として成り立つ。
    if parts.len() == 1 && head.chars().count() <= 1 && !ANAPHORIC.contains(&head) {
        return None;
    }
    // 直前が指示の連体詞であれば、前を指している。
    if before > 0 {
        let t = &toks[before - 1];
        if t.pos1 == "連体詞" && ANAPHORIC.contains(&t.surface.as_str()) {
            return Some(POINTS_BACK.to_string());
        }
    }
    parts.reverse();
    let name = parts.concat();
    let name = name.trim_start_matches('の').to_string();
    if name.is_empty() {
        return None;
    }
    if ANAPHORIC.contains(&name.as_str()) {
        return Some(POINTS_BACK.to_string());
    }
    Some(name)
}

/// 主題が直前の文に現れているか。一方が他方を含む場合も繋がりとみなす。
///
/// `閾値の較正` と `閾値` は同じ対象を指す。1文字の一致は偶然が多いため数えない。
fn linked(topic: &str, prev: &[String]) -> bool {
    prev.iter()
        .filter(|w| w.chars().count() >= 2)
        .any(|w| topic.contains(w.as_str()) || w.contains(topic))
}

pub fn analyze(prose: &str, body: &str, morph: &dyn Morphology) -> JaMetrics {
    let body_toks = morph.tokenize(body);
    let surfaces: Vec<String> = body_toks.iter().map(|t| t.surface.clone()).collect();
    let body_chars = count_chars(body);
    let prose_chars = count_chars(prose);

    let mut kango = 0usize;
    let mut goshu_total = 0usize;
    for t in &body_toks {
        if t.is_content_word() {
            match t.goshu {
                "漢" => {
                    kango += 1;
                    goshu_total += 1;
                }
                "和" | "外" | "混" => goshu_total += 1,
                _ => {}
            }
        }
    }

    let keishiki = body_toks
        .iter()
        .filter(|t| t.pos1 == "名詞" && KEISHIKI_MEISHI.contains(&t.surface.as_str()))
        .count();
    let demo = body_toks
        .iter()
        .filter(|t| DEMONSTRATIVES.contains(&t.surface.as_str()))
        .count();

    let prose_toks = morph.tokenize(prose);
    let mut renyo = 0usize;
    let mut te = 0usize;
    for i in 0..prose_toks.len().saturating_sub(1) {
        let next_is_comma = prose_toks[i + 1].surface == "、";
        if !next_is_comma {
            continue;
        }
        if prose_toks[i].is_renyo_verb() {
            renyo += 1;
        }
        if prose_toks[i].is_te_conjunctive() {
            te += 1;
        }
    }

    let kanji = body.chars().filter(|c| is_kanji(*c)).count();
    let ja_chars = body.chars().filter(|c| is_japanese_char(*c)).count();

    let renyo_per_1k = per_1k(renyo, prose_chars);
    let te_per_1k = per_1k(te, prose_chars);
    let ratio = if te_per_1k < MIN_TE_FOR_RATIO {
        None
    } else {
        Some(renyo_per_1k / te_per_1k)
    };

    JaMetrics {
        mattr100: mattr(&surfaces, MATTR_WINDOW),
        tokens: surfaces.len(),
        renyo_te_ratio: ratio,
        renyo_per_1k,
        te_per_1k,
        keishiki_meishi_per_1k: per_1k(keishiki, body_chars),
        demonstrative_per_1k: per_1k(demo, body_chars),
        wago_verb_ratio: super::wago_verbs::count_table_verbs(&body_toks).wago_ratio(),
        kango_ratio: if goshu_total == 0 {
            0.0
        } else {
            kango as f64 / goshu_total as f64
        },
        kanji_ratio: if ja_chars == 0 {
            0.0
        } else {
            kanji as f64 / ja_chars as f64
        },
        sentences: split_sentences_ja(prose).len(),
        prose_chars,
        body_chars,
    }
}

#[cfg(test)]
mod tests {

    // 主題の移り方。Centering Theory の遷移を、日本語の係助詞で数える。
    // 人間の文書 590 件の中央は 29.0% から 31.2%、AI 56 件の中央は 40.5% である。
    const SPEC: &str = "閾値|名詞|普通名詞||漢 較正|名詞|普通名詞||漢 外れ値|名詞|普通名詞||混 \
         境界|名詞|普通名詞||漢 標本|名詞|普通名詞||漢 は|助詞|係助詞||和 を|助詞|格助詞||和 \
         が|助詞|格助詞||和 の|助詞|格助詞||和 使う|動詞|一般|終止形-一般|和 \
         少ない|形容詞|一般|終止形-一般|和 破綻|名詞|普通名詞||漢 する|動詞|非自立可能|終止形-一般|和 \
         。|補助記号|句点||記号 、|補助記号|読点||記号";

    #[test]
    fn 主題が前の文に無ければ急な転換と数える() {
        let m = FakeMorphology::from_spec(SPEC);
        // 2文目の主題「標本」は1文目に現れない。急な転換である。
        let pars = vec![(
            1usize,
            "閾値の較正は外れ値境界を使う。標本の数は少ない。".to_string(),
        )];
        assert_eq!(topic_shift_ratio(&pars, &m, 1), Some(1.0));
    }

    #[test]
    fn 主題が前の文に現れていれば転換と数えない() {
        let m = FakeMorphology::from_spec(SPEC);
        // 2文目の主題「外れ値境界」は1文目に現れている。
        let pars = vec![(
            1usize,
            "閾値の較正は外れ値境界を使う。外れ値境界は破綻する。".to_string(),
        )];
        assert_eq!(topic_shift_ratio(&pars, &m, 1), Some(0.0));
    }

    #[test]
    fn 主題を立てない文は数えない() {
        let m = FakeMorphology::from_spec(SPEC);
        // 2文目は主題を省略している。急な転換ではない。
        let pars = vec![(
            1usize,
            "閾値の較正は外れ値境界を使う。標本の数が少ない。".to_string(),
        )];
        assert_eq!(topic_shift_ratio(&pars, &m, 1), Some(0.0));
    }

    #[test]
    fn 母数が足りなければ算出しない() {
        let m = FakeMorphology::from_spec(SPEC);
        let pars = vec![(
            1usize,
            "閾値の較正は外れ値境界を使う。標本の数は少ない。".to_string(),
        )];
        assert_eq!(topic_shift_ratio(&pars, &m, 20), None);
    }
    use super::*;
    use crate::tokenizer::FakeMorphology;

    fn morph() -> FakeMorphology {
        FakeMorphology::from_spec(
            "設定|名詞|普通名詞||漢 を|助詞|格助詞||和 変更|名詞|普通名詞||漢 \
             し|動詞|非自立可能|連用形-一般|和 て|助詞|接続助詞||和 \
             こと|名詞|普通名詞||和 これ|代名詞|||和 する|動詞|非自立可能|終止形-一般|和",
        )
    }

    #[test]
    fn renyo_and_te_are_counted_only_before_a_comma() {
        // 25字である。読点の直前にあるのは、連用形が2つ、テが1つ、終止形が1つである。
        let prose = "変更し、変更し、変更して、変更し変更して変更する、";
        let m = analyze(prose, prose, &morph());
        assert!((m.renyo_per_1k - 80.0).abs() < 1e-9, "{}", m.renyo_per_1k);
        assert!((m.te_per_1k - 40.0).abs() < 1e-9, "{}", m.te_per_1k);
        assert_eq!(m.renyo_te_ratio, Some(2.0));
    }

    #[test]
    fn ratio_is_none_when_te_is_absent() {
        let m = analyze("設定を変更し、", "設定を変更し、", &morph());
        assert!(m.renyo_te_ratio.is_none());
    }

    #[test]
    fn kango_ratio_counts_only_content_words() {
        // 自立語は 設定(漢) 変更(漢) する(和) こと(和) の4語であり 2/4 になる。
        // 助詞「を」を分母に入れると 2/5 = 0.4 に下がる。
        let m = analyze("設定を変更すること", "設定を変更すること", &morph());
        assert!(
            (m.kango_ratio - 0.5).abs() < 1e-9,
            "kango={}",
            m.kango_ratio
        );
    }

    #[test]
    fn keishiki_meishi_is_counted_on_body_not_prose() {
        let m = analyze("", "ことこと", &morph());
        assert!(m.keishiki_meishi_per_1k > 0.0);
    }

    #[test]
    fn demonstratives_are_counted() {
        let m = analyze("", "これこれ", &morph());
        assert!(m.demonstrative_per_1k > 0.0);
    }
}
