//! 文書スコープの指標。位置を持たない。
//! 多くが「欠落」の指摘であり、原理的に位置がない。
pub mod en;
pub mod ja;
pub mod wago_verbs;

/// 移動窓による語彙多様性。窓幅は 100 トークン。
/// 日英どちらでも AI が人間帯を上回る、最も頑健な指標。
pub const MATTR_WINDOW: usize = 100;

pub fn mattr<T: AsRef<str>>(tokens: &[T], window: usize) -> f64 {
    use std::collections::HashMap;
    if tokens.is_empty() {
        return 0.0;
    }
    let window = window.min(tokens.len());
    let mut occurrences_in_window: HashMap<&str, usize> = HashMap::new();
    let mut sum_of_type_token_ratios = 0.0;
    for (end, entering) in tokens.iter().enumerate() {
        *occurrences_in_window.entry(entering.as_ref()).or_default() += 1;
        if end >= window {
            let leaving = tokens[end - window].as_ref();
            let left = occurrences_in_window.get_mut(leaving).expect("窓の中の語");
            *left -= 1;
            if *left == 0 {
                occurrences_in_window.remove(leaving);
            }
        }
        if end + 1 >= window {
            sum_of_type_token_ratios += occurrences_in_window.len() as f64 / window as f64;
        }
    }
    let windows = tokens.len() - window + 1;
    sum_of_type_token_ratios / windows as f64
}

/// 1000 単位あたりに正規化する。分母が 0 なら 0 を返す。
pub fn per_1k(count: usize, total: usize) -> f64 {
    if total == 0 {
        0.0
    } else {
        count as f64 / total as f64 * 1000.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toks(words: &[&str]) -> Vec<String> {
        words.iter().map(|s| s.to_string()).collect()
    }

    fn mattr_recounting_every_window(tokens: &[String], window: usize) -> f64 {
        use std::collections::HashSet;
        let window = window.min(tokens.len());
        let ratios: Vec<f64> = tokens
            .windows(window)
            .map(|w| w.iter().collect::<HashSet<_>>().len() as f64 / window as f64)
            .collect();
        ratios.iter().sum::<f64>() / ratios.len() as f64
    }

    #[test]
    fn the_sliding_window_gives_the_same_value_as_recounting_every_window() {
        let tokens: Vec<String> = (0..500u32)
            .map(|i| (i.wrapping_mul(2654435761) % 37).to_string())
            .collect();
        for window in [1, 7, 100, 500, 900] {
            assert_eq!(
                mattr(&tokens, window),
                mattr_recounting_every_window(&tokens, window),
                "window {window}"
            );
        }
    }

    #[test]
    fn mattr_of_all_distinct_is_one() {
        let t = toks(&["a", "b", "c"]);
        assert!((mattr(&t, 100) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn mattr_of_all_same_is_small() {
        let t = toks(&["a", "a", "a", "a"]);
        assert!((mattr(&t, 100) - 0.25).abs() < 1e-9);
    }

    #[test]
    fn mattr_uses_window_when_long_enough() {
        let t: Vec<String> = (0..10).map(|i| (i % 2).to_string()).collect();
        assert!((mattr(&t, 4) - 0.5).abs() < 1e-9);
    }

    #[test]
    fn per_1k_handles_zero_denominator() {
        assert_eq!(per_1k(5, 0), 0.0);
        assert!((per_1k(5, 1000) - 5.0).abs() < 1e-9);
    }
}
