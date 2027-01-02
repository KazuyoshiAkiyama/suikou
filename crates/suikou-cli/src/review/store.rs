//! レビューのコメントの型と、TOML の読み書き。
//!
//! 日時の換算を自前で書く。`chrono` を足すためだけに依存を増やさない。
//! 協定世界時で扱う。地域時を使うと、同じレビューの記録が端末によって
//! 別の名前になる。

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// 1件のコメント。位置が決まらない場合は `file` から下を持たない。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Comment {
    pub id: u32,
    /// 画面の経路。接頭辞を含む。
    pub page: String,
    pub file: Option<String>,
    pub line: Option<usize>,
    pub column: Option<usize>,
    /// `word`、`line`、`block` のいずれか。
    pub scope: String,
    /// 選択された文字列。位置を解き直す手掛かりであり、こちらが正である。
    pub quote: String,
    pub body: String,
    /// 選択を含むブロックの文字列。原文の照合に使う。
    pub block: String,
    pub before: String,
    pub after: String,
    pub resolved: bool,
    /// 位置が一意に決まらない場合の行番号。
    #[serde(default)]
    pub candidates: Vec<usize>,
}

/// 1回のレビュー。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Review {
    /// `open` か `ready`。完了を押すと `ready` になる。
    pub status: String,
    pub built: String,
    pub content: String,
    #[serde(default)]
    pub comment: Vec<Comment>,
}

pub fn load(path: &Path) -> Result<Review> {
    let raw = std::fs::read_to_string(path).with_context(|| {
        crate::tr!(
            "レビューの記録を読めない: {}",
            "cannot read the review record: {}",
            path.display()
        )
    })?;
    toml::from_str(&raw).with_context(|| {
        crate::tr!(
            "レビューの記録を解釈できない: {}",
            "cannot parse the review record: {}",
            path.display()
        )
    })
}

pub fn save(path: &Path, review: &Review) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).with_context(|| {
            crate::tr!(
                "ディレクトリを作れない: {}",
                "cannot create the directory: {}",
                dir.display()
            )
        })?;
    }
    let body = toml::to_string_pretty(review).context(crate::tr!(
        "レビューの記録を組み立てられない",
        "cannot serialize the review record"
    ))?;
    // 作業用のファイルへ書いてから置き換える。書き込みの最中に中断すると、
    // そのまま書く形では記録が途中で切れる。
    let tmp = path.with_extension("toml.writing");
    std::fs::write(&tmp, body).with_context(|| {
        crate::tr!(
            "レビューの記録を書けない: {}",
            "cannot write the review record: {}",
            tmp.display()
        )
    })?;
    std::fs::rename(&tmp, path).with_context(|| {
        crate::tr!(
            "レビューの記録を置き換えられない: {}",
            "cannot replace the review record: {}",
            path.display()
        )
    })
}

/// まだ使われていない `dir/<年月日-時分>.toml` を返す。
///
/// 同じ分に2回目のレビューを始めると名前が重なる。重なったまま書くと、
/// 先のレビューの記録が丸ごと消える。番号を送って別の名前にする。
pub fn open_file(dir: &Path, epoch_secs: u64) -> PathBuf {
    let base = stamp(epoch_secs);
    let first = dir.join(format!("{base}.toml"));
    if !first.exists() {
        return first;
    }
    for n in 2..1000 {
        let p = dir.join(format!("{base}-{n}.toml"));
        if !p.exists() {
            return p;
        }
    }
    first
}

/// 紀元からの秒を `2026-11-29-0120` の形へ換算する。
pub fn stamp(epoch_secs: u64) -> String {
    let days = (epoch_secs / 86_400) as i64;
    let rest = epoch_secs % 86_400;
    let (y, m, d) = civil_from_days(days);
    format!(
        "{:04}-{:02}-{:02}-{:02}{:02}",
        y,
        m,
        d,
        rest / 3600,
        (rest % 3600) / 60
    )
}

/// 1970-01-01 からの日数を年月日へ直す。
///
/// 3月を年の初めとみなして閏日を年末へ送る。この置き換えにより、
/// 閏年の分岐を書かずに済む。
///
/// Howard Hinnant が公開した暦の換算のアルゴリズムに基づく。
/// <https://howardhinnant.github.io/date_algorithms.html>
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 日時の印は協定世界時で作る() {
        assert_eq!(stamp(0), "1970-01-01-0000");
        // 2026-11-29T01:20:00Z
        assert_eq!(stamp(1_795_915_200), "2026-11-29-0120");
        // 閏日を含む年。2024-02-29T23:59:00Z
        assert_eq!(stamp(1_709_251_140), "2024-02-29-2359");
    }

    #[test]
    fn 同じ分に2回目を開くと別の名前になる() {
        let dir = std::env::temp_dir().join(format!(
            "suikou-review-store-collision-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let first = open_file(&dir, 0);
        assert_eq!(first.file_name().unwrap(), "1970-01-01-0000.toml");
        std::fs::write(&first, "status = \"ready\"\n").unwrap();
        let second = open_file(&dir, 0);
        assert_eq!(second.file_name().unwrap(), "1970-01-01-0000-2.toml");
        // 先の記録は残る。
        assert!(std::fs::read_to_string(&first).unwrap().contains("ready"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn 保存は作業用のファイルを残さない() {
        let dir =
            std::env::temp_dir().join(format!("suikou-review-store-atomic-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("r.toml");
        let review = Review {
            status: "open".into(),
            built: "b".into(),
            content: "c".into(),
            comment: vec![],
        };
        save(&path, &review).unwrap();
        save(&path, &review).unwrap();
        let left: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(left, vec!["r.toml".to_string()], "作業用のファイルが残った");
        assert!(load(&path).is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn 保存した内容を読み戻せる() {
        let dir =
            std::env::temp_dir().join(format!("suikou-review-store-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = open_file(&dir, 0);
        assert_eq!(path.file_name().unwrap(), "1970-01-01-0000.toml");

        let review = Review {
            status: "open".into(),
            built: "docs/site".into(),
            content: "docs/content".into(),
            comment: vec![
                Comment {
                    id: 1,
                    page: "/ja/design/".into(),
                    file: Some("docs/content/ja/design.md".into()),
                    line: Some(124),
                    column: Some(1),
                    scope: "block".into(),
                    quote: "語彙の指標".into(),
                    body: "理由より先に結論を置いてほしい".into(),
                    block: "語彙の指標が箇条書きを含める理由は".into(),
                    before: String::new(),
                    after: "が箇条書き".into(),
                    resolved: true,
                    candidates: vec![],
                },
                Comment {
                    id: 2,
                    page: "/ja/design/".into(),
                    file: None,
                    line: None,
                    column: None,
                    scope: "word".into(),
                    quote: "検査".into(),
                    body: "前段と揃っていない".into(),
                    block: "検査する".into(),
                    before: String::new(),
                    after: String::new(),
                    resolved: false,
                    candidates: vec![218, 274],
                },
            ],
        };
        save(&path, &review).unwrap();
        let back = load(&path).unwrap();
        assert_eq!(back.status, "open");
        assert_eq!(back.comment.len(), 2);
        assert_eq!(back.comment[0].line, Some(124));
        assert_eq!(back.comment[1].candidates, vec![218, 274]);
        assert_eq!(back.comment[1].file, None);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
