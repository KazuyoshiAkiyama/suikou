//! `suikou hook` の実装。hook の JSON を標準入力から読み、hook の JSON を標準出力へ出す。
//!
//! 判定をしない。複数の文を持つ段落の位置を並べ、意図の確認を促すだけである。
//! 関係を示す語の不足は規則の引き金にならない。段落単位ではプロの日本語訳の
//! 2文段落の84%が語を持たず、文書単位では日本語の手順書200件の中央が 0.0% である。
//! 経緯は D-56 にある。
//!
//! 対象は日本語の Markdown に限る。関係を示す語の表は日本語のものである。

use anyhow::{bail, Context, Result};
use std::io::Read;
use suikou_core::lang::Lang;
use suikou_core::markdown::{split_sentences_ja, Document};

/// 一度に並べる段落の数。多いと読まれない。
const MAX_PARAGRAPHS: usize = 5;

pub fn run(event: &str) -> Result<()> {
    match event {
        "config" => {
            println!("{}", config_json());
            Ok(())
        }
        "post-tool-use" => {
            let mut raw = String::new();
            std::io::stdin()
                .read_to_string(&mut raw)
                .context(crate::tr!("標準入力を読めない", "cannot read standard input"))?;
            let context = match target_path(&raw) {
                Some(path) => match std::fs::read_to_string(&path) {
                    Ok(src) => question(&path, &src, written(&raw).as_deref()),
                    // 読めないファイルは黙って見送る。hook は書き込みを妨げない。
                    Err(_) => None,
                },
                None => None,
            };
            println!("{}", envelope(context));
            Ok(())
        }
        other => bail!("{}", crate::tr!("hook のイベントは post-tool-use と config のいずれかとする。与えられた値は {other}", "the hook event must be post-tool-use or config. Got {other}"
        )),
    }
}

/// 入力の JSON から対象のパスを取り出す。
///
/// `tool_input.file_path` を先に見る。`Write` と `Edit` はどちらもここへ入れる。
/// `tool_response.filePath` は後から見る。欄の名前が揃っていないためである。
fn target_path(raw: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(raw).ok()?;
    let path = v["tool_input"]["file_path"]
        .as_str()
        .or_else(|| v["tool_response"]["filePath"].as_str())?;
    Some(path.to_string())
}

/// 入力の JSON から、今回書き込んだ文字列を取り出す。
///
/// `Edit` は `new_string`、`Write` は `content` に入る。これで絞ると、
/// 直した段落だけを問える。欄が無い場合は絞らない。
fn written(raw: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(raw).ok()?;
    let text = v["tool_input"]["new_string"]
        .as_str()
        .or_else(|| v["tool_input"]["content"].as_str())?;
    Some(text.to_string())
}

/// 書き込んだ文字列が占める行の範囲。1 始まりで、両端を含む。
///
/// 文字列の包含では絞れない。段落の一部だけを書き換えた場合、段落全体は
/// 書き込んだ文字列に含まれない。書き込んだ位置を行に直して範囲で見る。
fn written_lines(src: &str, written: &str) -> Option<(usize, usize)> {
    let at = src.find(written)?;
    let start = src[..at].matches('\n').count() + 1;
    Some((start, start + written.matches('\n').count()))
}

/// 質問の本文。対象でなければ `None` を返す。
fn question(path: &str, src: &str, written: Option<&str>) -> Option<String> {
    if !path.ends_with(".md") {
        return None;
    }
    if crate::check::resolve_lang("auto", src).ok()? != Lang::Ja {
        return None;
    }
    // 今回書き込んだ範囲に絞る。書き込んだ文字列を本文の中に見つけられない
    // 場合は問わない。文書の全段落を並べると読まれない。
    let range = match written {
        Some(w) => Some(written_lines(src, w)?),
        None => None,
    };
    let doc = Document::parse(src);
    let lines: Vec<usize> = doc
        .blocks
        .iter()
        .filter(|b| b.kind == suikou_core::markdown::BlockKind::Prose)
        .filter(|b| split_sentences_ja(&b.text).len() >= 2)
        .filter(|b| match range {
            Some((start, end)) => b.line >= start && b.line <= end,
            None => true,
        })
        .map(|b| b.line)
        .collect();
    if lines.is_empty() {
        return None;
    }
    let shown: Vec<String> = lines
        .iter()
        .take(MAX_PARAGRAPHS)
        .map(|l| format!("{l}行"))
        .collect();
    let rest = lines.len().saturating_sub(shown.len());
    let tail = if rest > 0 {
        format!("。ほかに {rest} 箇所ある")
    } else {
        String::new()
    };
    let mut text = format!(
        "{path} で、複数の文を持つ段落は {}{tail}。\n\
         それぞれの段落について、2文目以降が前の文に対して何であるかを確認する。\
         条件、目的、手段、理由、帰結、逆接、対比、例示、換言のいずれかであれば、\
         関係を示す単語を置く。表は `ja-style` スキルにある。\n\
         いずれにも当たらない段落はそのままでよい。意図が決まらない段落は利用者へ問う。",
        shown.join("、")
    );
    if explains_reasoning(path, src) {
        text.push_str(
            "\nこの文書は考えの筋道を説明するドキュメントタイプである。各段落について、\
             抽象的な主張には例示を、密度の高い主張には言い換えを追加できないかを\
             確認する。追加できない段落はそのままでよい。",
        );
    }
    Some(text)
}

fn explains_reasoning(path: &str, src: &str) -> bool {
    let env = crate::check::Env::load().unwrap_or_default();
    crate::check::resolve_doctype(&env, src, Some(std::path::Path::new(path)))
        .and_then(|name| suikou_core::structure::doctypes().get(&name))
        .is_some_and(|doctype| doctype.explains_reasoning)
}

/// hook の応答を組む。問うことが無ければ空の対象を返す。
fn envelope(context: Option<String>) -> String {
    match context {
        None => "{}".to_string(),
        Some(text) => serde_json::json!({
            "hookSpecificOutput": {
                "hookEventName": "PostToolUse",
                "additionalContext": text,
            }
        })
        .to_string(),
    }
}

/// `.claude/settings.json` へ追記する JSON。
///
/// 利用者が JSON を手で写す必要をなくす。`plamo-translate` の `show-claude-config`
/// が同じ構えを取っている。
pub(crate) const POST_TOOL_USE_COMMAND: &str = "suikou hook post-tool-use";

pub(crate) fn post_tool_use_entry() -> serde_json::Value {
    serde_json::json!({
        "matcher": "Write|Edit",
        "hooks": [{ "type": "command", "command": POST_TOOL_USE_COMMAND }],
    })
}

fn config_json() -> String {
    serde_json::to_string_pretty(&serde_json::json!({
        "hooks": { "PostToolUse": [post_tool_use_entry()] }
    }))
    .expect("組み立てた JSON")
}

#[cfg(test)]
mod tests {
    use super::*;

    const JA_TWO: &str = "# 退避の手順\n\n退避は毎日午前3時に実行する。世代は7つ保持する。\n";
    const JA_ONE: &str = "# 退避の手順\n\n退避は毎日午前3時に実行する。\n\n世代は7つ保持する。\n";
    const EN_WITH_JA_QUOTE: &str = "# Backup\n\nThe backup runs at three every morning. Seven generations are kept. The restore is rehearsed every quarter, and the steps live in a separate document that the operator keeps open during the rehearsal. The next paragraph quotes the original notice, which was written in another language for the on-site staff who run the backup by hand when the scheduler is down.\n\n退避は毎日実行する。世代は7つ保持する。\n";

    const JA_DESIGN: &str = "---\ntitle: \"設計\"\ndoctype: \"design\"\n---\n\n# 設計\n\n退避は毎日午前3時に実行する。世代は7つ保持する。\n";
    const JA_HOWTO: &str = "---\ntitle: \"手順\"\ndoctype: \"howto\"\n---\n\n# 手順\n\n退避は毎日午前3時に実行する。世代は7つ保持する。\n";

    #[test]
    fn 説明の文書でだけ言い換えを置けるかも問う() {
        let design = question("docs/design.md", JA_DESIGN, None).expect("問いが出る");
        assert!(design.contains("言い換え"), "{design}");
        let howto = question("docs/howto.md", JA_HOWTO, None).expect("問いが出る");
        assert!(!howto.contains("言い換え"), "{howto}");
    }

    #[test]
    fn the_written_text_comes_from_the_edit_or_the_write() {
        let edit = r#"{"tool_input":{"new_string":"直した段落"}}"#;
        assert_eq!(written(edit).as_deref(), Some("直した段落"));
        let write = r#"{"tool_input":{"content":"全文"}}"#;
        assert_eq!(written(write).as_deref(), Some("全文"));
        assert_eq!(written("{}"), None);
    }

    // 今回書き込んだ範囲に絞る。書き込みごとに文書の全段落を問うと読まれない。
    #[test]
    fn only_the_written_paragraphs_raise_the_question() {
        let src = "# 題\n\n退避は午前3時に実行する。世代は7つ保持する。\n\n復旧は四半期ごとに試す。手順は別の文書にある。\n";
        let all = question("docs/a.md", src, None).expect("全部を問う");
        assert!(all.contains("3行") && all.contains("5行"), "{all}");
        let narrowed =
            question("docs/a.md", src, Some("復旧は四半期ごとに試す。")).expect("絞って問う");
        assert!(narrowed.contains("5行"), "{narrowed}");
        assert!(!narrowed.contains("3行"), "{narrowed}");
    }

    // 段落の一部だけを書き換えた場合も、その段落を問う。
    #[test]
    fn a_partial_edit_still_names_its_paragraph() {
        let src = "# 題\n\n退避は午前3時に実行する。世代は7つ保持する。\n";
        let q = question("docs/a.md", src, Some("世代は7つ")).expect("問う");
        assert!(q.contains("3行"), "{q}");
    }

    // 書き込んだ文字列を本文の中に見つけられない場合は問わない。
    // 文書の全段落を並べると読まれない。
    #[test]
    fn a_write_that_does_not_match_raises_no_question() {
        let src = "# 題\n\n退避は午前3時に実行する。世代は7つ保持する。\n";
        assert_eq!(written_lines(src, "無い文字列"), None);
        assert!(question("docs/a.md", src, Some("無い文字列")).is_none());
    }

    #[test]
    fn the_path_comes_from_the_tool_input() {
        let raw = r#"{"tool_name":"Write","tool_input":{"file_path":"docs/a.md"}}"#;
        assert_eq!(target_path(raw).as_deref(), Some("docs/a.md"));
    }

    #[test]
    fn the_path_falls_back_to_the_tool_response() {
        let raw = r#"{"tool_name":"Edit","tool_response":{"filePath":"docs/b.md"}}"#;
        assert_eq!(target_path(raw).as_deref(), Some("docs/b.md"));
    }

    #[test]
    fn input_without_a_path_is_not_a_target() {
        assert_eq!(target_path("{}"), None);
        assert_eq!(target_path("壊れた JSON"), None);
    }

    // 判定をしない。複数の文を持つ段落の位置を並べ、意図を問うだけである。
    #[test]
    fn a_paragraph_of_two_sentences_raises_the_question() {
        let q = question("docs/a.md", JA_TWO, None).expect("質問が出る");
        assert!(q.contains("docs/a.md"));
        assert!(q.contains("3行"), "{q}");
        for relation in [
            "条件", "目的", "手段", "理由", "帰結", "逆接", "対比", "例示", "換言",
        ] {
            assert!(q.contains(relation), "{relation} が無い");
        }
        assert!(q.contains("利用者"));
    }

    #[test]
    fn one_sentence_paragraphs_raise_no_question() {
        assert!(question("docs/a.md", JA_ONE, None).is_none());
    }

    // 関係を示す語の表は日本語のものである。英語の文書では、日本語の引用があっても問わない。
    #[test]
    fn an_english_document_raises_no_question() {
        assert!(question("docs/a.md", EN_WITH_JA_QUOTE, None).is_none());
    }

    #[test]
    fn a_file_that_is_not_markdown_raises_no_question() {
        assert!(question("src/main.rs", JA_TWO, None).is_none());
    }

    #[test]
    fn nothing_to_ask_is_an_empty_object() {
        assert_eq!(envelope(None).trim(), "{}");
    }

    #[test]
    fn the_question_goes_into_additional_context() {
        let out = envelope(Some("問い".to_string()));
        let v: serde_json::Value = serde_json::from_str(&out).expect("JSON である");
        assert_eq!(v["hookSpecificOutput"]["hookEventName"], "PostToolUse");
        assert_eq!(v["hookSpecificOutput"]["additionalContext"], "問い");
    }

    #[test]
    fn the_config_names_the_event_and_the_command() {
        let v: serde_json::Value = serde_json::from_str(&config_json()).expect("JSON である");
        let entry = &v["hooks"]["PostToolUse"][0];
        assert_eq!(entry["matcher"], "Write|Edit");
        assert_eq!(entry["hooks"][0]["command"], "suikou hook post-tool-use");
    }

    #[test]
    fn an_unknown_event_is_an_error() {
        let err = run("no-such-event").unwrap_err().to_string();
        assert!(err.contains("post-tool-use"), "{err}");
    }
}
