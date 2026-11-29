//! 基準の版から変わった箇所を、文と文の中の範囲で求める。
//!
//! 行ではなく文で比べる。Markdown の1行は段落1つにあたることが多く、行で
//! 比べると1単語の変更で段落の全体が変更として出る。
//!
//! 基準の版は git から取る。CLI が外部のプロセスを起動するのはここだけである。
//! git が無い場合と、リポジトリの外にある場合は、何も強調しない。

use std::collections::HashSet;
use std::path::Path;
use std::process::Command;

use super::resolve;

/// 強調する範囲。`text` は画面で探す文であり、`from` と `len` がその中の範囲を文字数で示す。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub from: usize,
    pub len: usize,
    /// 基準の側で同じ位置にあった文字列。新しい文では空になる。
    /// `len` が 0 の場合は、この文字列が削られたことを示す。
    pub was: String,
}

/// 似た旧文とみなす下限。共通する前後の長さが新しい文のこの比率に満たなければ、
/// 文の全体を新しいものとして扱う。
const SIMILAR: f64 = 0.5;

/// 旧い原文に無い文を返す。似た旧文がある場合は、変わった範囲だけに絞る。
pub fn changed(old: &str, new: &str) -> Vec<Span> {
    let old_units = resolve::units(old);
    let known: HashSet<&str> = old_units.iter().map(|s| s.as_str()).collect();
    let mut out = Vec::new();
    for unit in resolve::units(new) {
        if known.contains(unit.as_str()) {
            continue;
        }
        let chars: Vec<char> = unit.chars().collect();
        let mut best = (0usize, 0usize);
        let mut best_old: Vec<char> = Vec::new();
        for o in &old_units {
            let oc: Vec<char> = o.chars().collect();
            let p = chars
                .iter()
                .zip(oc.iter())
                .take_while(|(a, b)| a == b)
                .count();
            let room = chars.len().min(oc.len()) - p;
            let s = chars
                .iter()
                .rev()
                .zip(oc.iter().rev())
                .take(room)
                .take_while(|(a, b)| a == b)
                .count();
            if p + s > best.0 + best.1 {
                best = (p, s);
                best_old = oc;
            }
        }
        let (mut p, mut s) = best;
        widen(&chars, &best_old, &mut p, &mut s);
        let similar = (p + s) as f64 >= SIMILAR * chars.len() as f64;
        if similar {
            // 削っただけの場合は長さが 0 になる。位置と変更前の文字列だけを渡す。
            let was: String = best_old[p..best_old.len() - s].iter().collect();
            out.push(Span {
                from: p,
                len: chars.len() - p - s,
                text: unit,
                was,
            });
        } else {
            out.push(Span {
                from: 0,
                len: chars.len(),
                text: unit,
                was: String::new(),
            });
        }
    }
    out
}

fn is_core(c: char) -> bool {
    ('\u{4E00}'..='\u{9FFF}').contains(&c) || ('ァ'..='ヶ').contains(&c) || c == 'ー'
}

fn is_hiragana(c: char) -> bool {
    ('ぁ'..='ん').contains(&c)
}

/// 変わった範囲を単語の切れ目まで広げる。
///
/// 文字で比べると `決まる` と `決定される` の差は `ま` と `定され` になり、
/// 変更前として示しても読めない。前は漢字とカタカナの連なりまで、後ろは
/// 送り仮名にあたる2文字までを範囲へ含める。共通の前後を削るだけなので、
/// 新旧のどちらにも同じ文字が入る。
fn widen(new: &[char], old: &[char], p: &mut usize, s: &mut usize) {
    if old.is_empty() {
        return;
    }
    while *p > 0 && is_core(new[*p - 1]) {
        *p -= 1;
    }
    let ends_in_core = |v: &[char]| v.len() > *p + *s && is_core(v[v.len() - *s - 1]);
    if ends_in_core(new) || ends_in_core(old) {
        while *s > 0 && is_core(new[new.len() - *s]) {
            *s -= 1;
        }
    }
    for _ in 0..2 {
        if *s > 0 && is_hiragana(new[new.len() - *s]) {
            *s -= 1;
        } else {
            break;
        }
    }
}

/// 基準の版での原文を返す。リポジトリの外にある場合と git が無い場合は `None` を返す。
/// 基準の版にファイルが無い場合は空の文字列を返す。新しいファイルの全体が変更にあたる。
pub fn old_source(path: &Path, rev: &str) -> Option<String> {
    let dir = path.parent()?;
    let name = path.file_name()?.to_str()?;
    let inside = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["rev-parse", "--is-inside-work-tree"])
        .output()
        .ok()?;
    if !inside.status.success() {
        return None;
    }
    let shown = Command::new("git")
        .arg("-C")
        .arg(dir)
        .arg("show")
        .arg(format!("{rev}:./{name}"))
        .output()
        .ok()?;
    if !shown.status.success() {
        return Some(String::new());
    }
    Some(String::from_utf8_lossy(&shown.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 変えていない文は出さない() {
        let src = "# 題\n\n閾値を較正する。標本を数える。\n";
        assert!(changed(src, src).is_empty());
    }

    #[test]
    fn 単語を変えた文は変わった範囲だけを出す() {
        let old = "# 題\n\n閾値は文書の型ごとに決まる。標本を数える。\n";
        let new = "# 題\n\n閾値は文書の型ごとに決定される。標本を数える。\n";
        let spans = changed(old, new);
        assert_eq!(spans.len(), 1, "{spans:?}");
        assert_eq!(spans[0].text, "閾値は文書の型ごとに決定される。");
        let part: String = spans[0]
            .text
            .chars()
            .skip(spans[0].from)
            .take(spans[0].len)
            .collect();
        // 文字の差は `定され` と `ま` だが、単語の切れ目まで広げて示す。
        assert_eq!(part, "決定される");
        assert_eq!(spans[0].was, "決まる");
    }

    #[test]
    fn 新しい文は全体を出す() {
        let old = "# 題\n\n閾値を較正する。\n";
        let new = "# 題\n\n閾値を較正する。主題は省略して引き継ぐ。\n";
        let spans = changed(old, new);
        assert_eq!(spans.len(), 1);
        assert_eq!(spans[0].from, 0);
        assert_eq!(spans[0].len, spans[0].text.chars().count());
    }

    #[test]
    fn 表は足した行だけを出す() {
        let old = "| 指標 | 値 |\n|---|---|\n| D9 | 0.8 |\n";
        let new = "| 指標 | 値 |\n|---|---|\n| D9 | 0.8 |\n| D10 | 0.40 |\n";
        let spans = changed(old, new);
        assert_eq!(spans.len(), 1, "{spans:?}");
        assert_eq!(spans[0].text, "D10 0.40");
    }

    #[test]
    fn 削った箇所は長さ0の範囲と変更前の文字列で出す() {
        let old = "# 題\n\n閾値は文書の型ごとに必ず決まる。\n";
        let new = "# 題\n\n閾値は文書の型ごとに決まる。\n";
        let spans = changed(old, new);
        assert_eq!(spans.len(), 1, "{spans:?}");
        assert_eq!(spans[0].len, 0);
        assert_eq!(spans[0].was, "必ず");
    }

    #[test]
    fn 送り仮名まで含めて単語で示す() {
        let spans = changed(
            "# 題\n\n採る指標は少ない。\n",
            "# 題\n\n採用する指標は少ない。\n",
        );
        let part: String = spans[0]
            .text
            .chars()
            .skip(spans[0].from)
            .take(spans[0].len)
            .collect();
        assert_eq!(part, "採用する");
        assert_eq!(spans[0].was, "採る");
    }

    #[test]
    fn 新しい文は変更前を持たない() {
        let spans = changed(
            "# 題\n\n閾値を較正する。\n",
            "# 題\n\n閾値を較正する。主題は省略して引き継ぐ。\n",
        );
        assert_eq!(spans[0].was, "");
    }
}
