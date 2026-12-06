//! `suikou brief` の実装。
//!
//! 生成の前にプロンプトへ貼る制約ブロックを作る。そのまま貼れる形で標準出力に返す。
//!
//! 中身は書式層と保守性層だけに絞ってある。MATTR や連用中止の比といった語彙と
//! 文の組み立ての指標はここに出さない。書式を抑える実験で、書式は指示で完全に
//! 消えるが語彙と組み立ては指示では変わらないと分かっているためである。
//! 詳しい根拠は `docs/content/ja/design.md` の「brief が出す縛り」を見よ。
//!
//! 保守性の規則も一様には書かない。M1（導入文）、M5（項目のそろい）、
//! M7（「など」終わり）は1文で足りる。指示がなくても起きない M2、M3、M4 は
//! 入れない。M6（時点依存語）だけは簡潔な指示では守られないと実測で分かって
//! いるため、水準によらず禁じる語をすべて列挙する。

use anyhow::{bail, Result};
use suikou_core::lang::Lang;
use suikou_core::rules::{TIME_DEPENDENT_EN, TIME_DEPENDENT_JA};
use suikou_core::structure::{writing_rules, DocType};

use crate::check::load_profile;

pub struct Options {
    pub profile: String,
    pub lang: String,
    pub detail: String,
    /// ドキュメントタイプ。与えると、禁止の一覧の前に節の型枠を出す。
    pub doctype: Option<String>,
}

/// `--detail` の水準。
///
/// 短い指示には出力を縮める役割があるため、既定は balanced とする。
/// concise はさらに切り詰め、detailed は規則ごとに根拠まで書く。
/// どの水準でも M6 の禁止語一覧だけは省略しない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Detail {
    Concise,
    Balanced,
    Detailed,
}

impl Detail {
    fn parse(s: &str) -> Result<Self> {
        match s {
            "concise" => Ok(Detail::Concise),
            "balanced" => Ok(Detail::Balanced),
            "detailed" => Ok(Detail::Detailed),
            other => bail!("{}", crate::tr!("--detail は concise、balanced、detailed のいずれかとする。与えられた値は {other}", "--detail must be concise, balanced or detailed. Got {other}"
            )),
        }
    }
}

/// brief は入力ファイルを取らないため、`auto` では文面から言語を判定できない。
/// 既定を日本語とする。
pub(crate) fn resolve_lang(spec: &str) -> Result<Lang> {
    match spec {
        "auto" | "ja" => Ok(Lang::Ja),
        "en" => Ok(Lang::En),
        other => bail!(
            "{}",
            crate::tr!(
                "--lang は auto、ja、en のいずれかとする。与えられた値は {other}",
                "--lang must be auto, ja or en. Got {other}"
            )
        ),
    }
}

pub fn run(opts: Options) -> Result<String> {
    // brief の中身はプロファイルの閾値に左右されないが、存在しない名前は
    // check と同じく早く落とす。プロファイルに brief 専用の設定は足していない。
    // 理由は D-21 にある。
    load_profile(&opts.profile)?;
    let lang = resolve_lang(&opts.lang)?;
    let detail = Detail::parse(&opts.detail)?;
    let dt = match &opts.doctype {
        Some(name) => Some(crate::doctype::lookup(name)?),
        None => None,
    };
    let mut out = String::new();
    if let Some(dt) = dt {
        out.push_str(&render_structure(dt, lang));
        out.push('\n');
        let name = opts.doctype.as_deref().unwrap_or_default();
        let samples = suikou_core::phrases::for_doctype(lang, name);
        if !samples.is_empty() {
            let limit = match detail {
                Detail::Detailed => usize::MAX,
                _ => MAX_SAMPLES,
            };
            out.push_str(&render_samples(&samples, lang, limit));
            out.push('\n');
        }
        let headings = suikou_core::phrases::headings_for_doctype(lang, name);
        if !headings.is_empty() {
            let limit = match detail {
                Detail::Detailed => usize::MAX,
                _ => MAX_HEADINGS,
            };
            out.push_str(&render_headings(&headings, lang, limit));
            out.push('\n');
        }
    }
    out.push_str(&render(lang, detail));
    Ok(out)
}

/// 1つのドキュメントタイプに示す書き方の例の上限。出力のトークン量を抑える。
/// `--detail detailed` では上限を設けず、すべての例を示す。
const MAX_SAMPLES: usize = 12;

/// 1つのドキュメントタイプに示す見出しの例の上限。文の例とは別に数える。
const MAX_HEADINGS: usize = 12;

/// 見出しとタイトルの例。人間の文書でよく使われる見出しの形に、その下に書く内容を添えて示す。
///
/// 形だけを計測した例（「〜設計」）には、その形を持つ見出しを付記する。
fn render_headings(samples: &[&suikou_core::phrases::Sample], lang: Lang, limit: usize) -> String {
    let (heading, intro) = match lang {
        Lang::Ja => (
            "# 見出しの例",
            "人間が書いた技術文書でよく使われる見出しとタイトルの形である。`〜` に具体的な語句が入る。\
             節に書く内容から選ぶ。文書に必要な節だけに使い、ここにある見出しをすべて設ける必要はない。",
        ),
        Lang::En => (
            "# Headings to draw on",
            "These headings and titles are common in technical documents written by people. `…` \
             stands for the specific words. Pick by what the section holds. Use only the ones the \
             document needs.",
        ),
    };
    let mut out = format!("{heading}\n\n{intro}\n\n");
    for s in samples.iter().take(limit) {
        let line = match (lang, s.example == s.text) {
            (Lang::Ja, true) => format!("- {}: 「{}」\n", s.function, s.text),
            (Lang::Ja, false) => format!("- {}: 「{}」（例: {}）\n", s.function, s.text, s.example),
            (Lang::En, true) => format!("- {}: \"{}\"\n", s.function, s.text),
            (Lang::En, false) => {
                format!(
                    "- {}: \"{}\" (for example, \"{}\")\n",
                    s.function, s.text, s.example
                )
            }
        };
        out.push_str(&line);
    }
    out
}

/// 書き方の例。人間の文書でよく使われる文の型と慣用の表現に、役割と例文と効果を添えて示す。
///
/// 禁止の一覧は避ける形を示すが、書く形は示さない。例は使うことを求めるものではない。
/// 型と表現の出所と、選ぶ基準は `suikou_core::phrases` にある。
fn render_samples(samples: &[&suikou_core::phrases::Sample], lang: Lang, limit: usize) -> String {
    let mut out = String::new();
    let (heading, intro, example, effect) = match lang {
        Lang::Ja => (
            "# 書き方の例",
            "人間が書いた技術文書でよく使われる文の型と表現である。`〜` に具体的な語句が入る。\
             文を書くときと手直しするときに、その文に持たせたい役割から選ぶ。\
             当てはまる箇所でだけ使い、文体（です・ます、である）は文書に合わせる。",
            "例",
            "効果",
        ),
        Lang::En => (
            "# Sentence patterns to draw on",
            "These sentence patterns and set phrases are common in technical documents written by \
             people. `…` stands for the specific words. When writing or revising a sentence, pick \
             by what the sentence has to do. Use one only where it fits.",
            "Example",
            "Effect",
        ),
    };
    out.push_str(&format!("{heading}\n\n{intro}\n\n"));
    for s in samples.iter().take(limit) {
        let text = match lang {
            Lang::Ja => format!("「{}」", s.text),
            Lang::En => format!("\"{}\"", s.text),
        };
        out.push_str(&format!(
            "- {}: {text}\n  {example}: {}\n  {effect}: {}\n",
            s.function, s.example, s.effect
        ));
    }
    out
}

fn render_structure(dt: &DocType, lang: Lang) -> String {
    let mut out = String::new();
    match lang {
        Lang::Ja => {
            out.push_str(&format!(
                "# 文書の組み立て\n\nドキュメントタイプ: {}\n\n",
                dt.description(lang)
            ));
            out.push_str("次の節をこの順に置く。節ごとに、読者がその節で知りたいことを示す。\n\n");
            for s in &dt.sections {
                let name = s
                    .names(lang)
                    .first()
                    .cloned()
                    .unwrap_or_else(|| s.id.clone());
                let mark = if s.required { "" } else { "（任意）" };
                out.push_str(&format!(
                    "- {name}{mark}… {} / {}\n",
                    s.question(lang),
                    s.writes(lang)
                ));
                // どれだけ書くかは、持っているドキュメントタイプでだけ示す。
                if !s.scale(lang).is_empty() {
                    out.push_str(&format!("  どれだけ: {}\n", s.scale(lang)));
                }
            }
            if !dt.notes(lang).is_empty() {
                out.push_str("\n# このドキュメントタイプで守ること\n\n");
                for n in dt.notes(lang) {
                    out.push_str(&format!("- {n}。\n"));
                }
            }
            if dt.explains_reasoning {
                out.push_str(
                    "\n# 考えの筋道を見せる\n\n\
                     結論だけでなく、そこへ至る筋道を書く。抽象的な主張の後には例を置き、\
                     密度の高い主張の後には言い換えを置く。人間が書いた技術文書では、\
                     関係を示す単語のうち例示が 8.5% から 19.6% を占める。AI が書いた\
                     文書では 0.0% である。\n\n\
                     操作を並べるときは、2つ目以降が1つ目に対して何であるかを示す。\
                     `設定を読む。検査する。` ではなく `設定を読む。これにより検査の\
                     対象が決まる。` の形にする。\n\n\
                     因果を示す1つの単語に偏らせない。`そのため` だけで繋ぐと、文の\
                     つながりが単調になる。\n",
                );
            }
            out.push_str("\n# 書き方\n\n");
        }
        Lang::En => {
            out.push_str(&format!(
                "# Structure\n\nDoctype: {}\n\n",
                dt.description(lang)
            ));
            out.push_str(
                "Use the sections below, in this order. Each one names the question it \
                 answers.\n\n",
            );
            for s in &dt.sections {
                let name = s
                    .names(lang)
                    .first()
                    .cloned()
                    .unwrap_or_else(|| s.id.clone());
                let mark = if s.required { "" } else { " (optional)" };
                out.push_str(&format!(
                    "- {name}{mark} — {} / {}\n",
                    s.question(lang),
                    s.writes(lang)
                ));
                // How much to write is shown only for the types that carry it.
                if !s.scale(lang).is_empty() {
                    out.push_str(&format!("  How much: {}\n", s.scale(lang)));
                }
            }
            if !dt.notes(lang).is_empty() {
                out.push_str("\n# What this document type requires\n\n");
                for n in dt.notes(lang) {
                    out.push_str(&format!("- {n}.\n"));
                }
            }
            if dt.explains_reasoning {
                out.push_str(
                    "\n# Show the line of thought\n\n\
                     Write the path to the conclusion, not only the conclusion. An abstract \
                     claim is followed by an example, and a dense claim by a restatement in \
                     other words. Human technical writing in English carries 1.2 to 4.1 \
                     examples per thousand words against 0.7 in AI writing, and more than \
                     half of AI documents contain none.\n\n\
                     Where operations follow one another, say what the second one is to the \
                     first. Not `Read the config. Run the check.` but `Read the config, which \
                     fixes what the check covers.`\n\n\
                     From the second sentence of a paragraph on, let the opening show the \
                     link: a relation word (`However`, `For example`, `As a result`) or a \
                     word that points back (`This`, `These`, `It`). Such openings make up 19% \
                     to 47% of later sentences in human documents at the median, against 13% \
                     in AI documents. Add one only where the relation is not already plain.\n\n\
                     Do not break the text into short sentences. Sentences of eight words or \
                     fewer are 8% to 9% of human reference writing and 17% of AI writing. \
                     Keep the clause that gives the reason or the condition.\n\n\
                     Do not lean on one causal word. Joining everything with the same marker \
                     flattens the prose.\n",
                );
            }
            out.push_str("\n# How to write it\n\n");
        }
    }
    out.push_str(&writing_rules(lang));
    out
}

fn render(lang: Lang, detail: Detail) -> String {
    match lang {
        Lang::Ja => render_ja(detail),
        Lang::En => render_en(detail),
    }
}

fn render_ja(detail: Detail) -> String {
    let words: String = TIME_DEPENDENT_JA
        .iter()
        .map(|word| format!("「{word}」"))
        .collect();
    let mut out = String::from("# 生成するときに守ること\n\n");
    match detail {
        Detail::Concise => {
            out.push_str("- 箇条書きの導入文は完全な文で書き、項目と文法的につなげない。\n");
            out.push_str("- 同じ箇条書きの項目は末尾の形をそろえる。\n");
            out.push_str("- 列挙を「など」「等」で終えない。\n");
            out.push_str("- 同じ種類の値が3つ以上ある場合は、値を表に書く。\n");
            out.push_str(&format!("- 次の語を使わない。{words}\n"));
            out.push_str("- 時点に触れる場合は、同じ文に西暦かバージョン番号を置く。時点に依存する語は、括弧で囲んだ基準の日付を文書の冒頭か末尾、または直後に示せば使える。\n");
            out.push_str(
                "- 先頭の段落は主題を主語にして、何であるかを述べる。背景や経緯から始めない。\n\
                 - 著者の備忘は本文に混ぜない。進行の状態、試して判明したことである。\n\
                 - 意味の狭い語を選ぶ。置く・作る・行うは複数の動作を兼ねる。\n\
                 - 名詞と動詞の組を確かめる。規範を置く→規範とする。\n\
                 - 身体の動作の像に寄った和語を使わない。外す→除外する、拾う→検出する。\n",
            );
        }
        Detail::Balanced => {
            out.push_str(
                "- 箇条書きの導入文は完全な文で書く。項目と文法的につながる形にしない。\n",
            );
            out.push_str(
                "- 同じ箇条書きの中で項目の末尾の形をそろえる。文で終える項目と体言で終える項目を混ぜない。\n",
            );
            out.push_str(
                "- 列挙を「など」「等」で終えない。網羅していないことは導入文の側で示す。\n",
            );
            out.push_str(
                "- 項目間の比較、変更の前後、内訳のように、同じ種類の値を複数示す場合は、値を表に書く。\n  \
                 地の文には、読者が覚えるべき値と、表が何を示すかだけを書く。\n  \
                 1つか2つの値は文に書き、表を作成しない。\n",
            );
            out.push_str("- 次の語は時点に依存し、文書を風化させる。基準となる日付を示さない場合は使わない。\n");
            out.push_str(&format!("  {words}\n"));
            out.push_str(
                "- 先頭の段落は主題を主語にして、何であるかを述べる。\n  \
                 背景、目的、経緯から始めない。参照した冒頭 831 件でこの3つは0件であった。\n\
                 - 著者の備忘は本文に混ぜない。進行の状態、試して判明したこと、未着手の箇所である。\n  \
                 読む側はそれを必要としない。決定の記録か作業の一覧へ回す。\n\
                 - 時点ではなく条件で書く。「現時点では A」ではなく「B の場合は A」とする。\n\
                 - 時点に触れる必要がある場合は、同じ文に西暦かバージョン番号を置いて係留する。\n  \
                 時点に依存する語は、括弧で囲んだ基準となる日付を文書の冒頭か末尾、またはその語の直後に示せば使える。\n\
                 - 意味の狭い語を選ぶ。和語か漢語かではなく、意味が限定されるかで選ぶ。\n  \
                 置く・作る・行うは複数の動作を兼ねる。替えた先が同じくらい広ければ得がない。\n\
                 - 名詞と動詞の組を確かめる。規範を置く→規範とする。\n  \
                 組だけを取り出して読み、不自然なら直す。\n\
                 - 身体の動作の像に寄った和語を使わず、抽象の漢語を選ぶ。\n  \
                 外す→除外する、落とす→除去する、拾う→検出する、寄せる→統一する。\n\
                 - 同じ対象は同じ語で呼ぶ。言い換えない。\n  \
                 読者は2つの語が同じものを指すと判断できない。\n\
                 - 段落の冒頭で直前の段落の主題を名詞で繰り返さない。この、その、これら で指す。\n\
                 - 次の語はカタカナ語で書く。記録→ログ、版→バージョン、道具→ツール。\n  \
                 ここに無い語は置き換えない。仕様や設計が与えた語をそのまま使う。\n\
                 - 出典は文書または章の末尾にまとめ、本文の途中に一覧を挟まない。\n  \
                 URL を持つ出典には必ずリンクを添える。読者が原典へ到達できない\
                 一覧は、根拠を示したことにならない。\n  \
                 URL が無い書籍や有償の規格は、出版社と刊行年で特定できる形にする。\n",
            );
        }
        Detail::Detailed => {
            out.push_str("## 先頭の段落\n\n");
            out.push_str(
                "文書の先頭の段落は、主題を主語にして何であるかを述べる。\
                 著名な OSS の README 240 件では、先頭に段落を持つものが 78%、\
                 そのうち 300 字以内が 83%、字数の中央値は 121 であった。\n\n\
                 背景、目的、経緯のどれからも始めない。\
                 参照した冒頭 831 件（README、Rust RFC、ADR、参照コーパス）で、\
                 この3つの形はいずれも0件であった。\n\n",
            );
            out.push_str("## 著者の備忘を混ぜない\n\n");
            out.push_str(
                "進行の状態、試して判明したこと、未着手の箇所は本文に置かない。\
                 読む側はそれを必要としない。一つの文書が複数の必要に同時に応えようとすると、\
                 どちらの読み手にも使いにくくなる。\n\n\
                 置き場所は分かれている。判断が分かれた箇所は決定の記録へ、\
                 確信のない値と見送った案は作業の一覧へ回す。\n\n",
            );
            out.push_str("## 箇条書きの導入文\n\n");
            out.push_str(
                "箇条書きの前に置く文は、それだけで完結した文にする。助詞や連用形で終えて\
                 項目とつながる形にすると、項目を増減したときに導入文だけが文法的に壊れ、\
                 直し忘れが起きる。体言止めでコロンを置く形は認めるが、助詞や連用形で\
                 終える形は避ける。\n\n",
            );
            out.push_str("## 項目の末尾のそろえ\n\n");
            out.push_str(
                "同じ箇条書きの中で、項目の文法的な終わり方をそろえる。文で終える項目と\
                 体言で終える項目が混在すると、読み手が箇条書き全体の構造を読み違える。\n\n",
            );
            out.push_str("## 同じ種類の値は表に書く\n\n");
            out.push_str(
                "項目間の比較、変更の前後、内訳のように、同じ種類の値を複数示す場合は、\
                 値を表に書く。地の文には、読者が覚えるべき値と、表が何を示すかだけを書く。\n\n\
                 1つか2つの値は文に書く。その場合は表を作成しない。\n\n",
            );
            out.push_str("## 冗長さの除去\n\n");
            out.push_str(
                "支えの単語を外して凝縮する。意味を担う単語は残す。意味を1つの単語へ\
                 詰め込む圧縮とは別の操作であり、造語を作ってはならない。\n\n\
                 `検査を行う` は `検査する` へ、`閾値に関する規則` は `閾値の規則` へ、\
                 `設定において指定する` は `設定で指定する` へ、`計測することが可能である` は\
                 `計測できる` へ直す。動詞を名詞にすると、それを支える軽い動詞が必要になる。\n\n\
                 意味が変わる箇所は触らない。`実験において観測された` を `実験で観測された` に\
                 すると場所の意味が強く出る。機械的に置き換えず、1件ずつ読む。\n\n",
            );
            out.push_str("## 出典の置き方\n\n");
            out.push_str(
                "出典は文書または章の末尾にまとめる。本文の途中に一覧を挟まない。\n\n\
                 URL を持つ出典には必ずリンクを添える。読者が原典へ到達できない一覧は、\
                 根拠を示したことにならない。URL が無い書籍や有償の規格は、出版社と\
                 刊行年で特定できる形にする。\n\n\
                 一次情報と二次情報を区別する。原文を読んでいない出典は、その旨を書く。\n\n",
            );
            out.push_str("## 他者の素材を取り込む場合\n\n");
            out.push_str(
                "他者が作ったものを成果物へ含める場合は、取得元と許諾の名前と著作権の\
                 表示を書く。ISC と MIT は、許諾の本文を複製へ含めることを条件に\
                 している。名前を書くだけでは条件を満たさない。\n\n\
                 計測や検証に使っただけで再配布しないものは、その旨を分けて書く。\
                 同梱したものと参照しただけのものを混ぜると、何に表示が要るかが\
                 読み取れなくなる。\n\n",
            );
            out.push_str("## 「など」終わりの禁止\n\n");
            out.push_str(
                "列挙の末尾を「など」「等」で締めない。網羅していないことを示す必要が\
                 あるときは、導入文の側で明示する。\n\n",
            );
            out.push_str("## 時点に依存する語と基準となる日付\n\n");
            out.push_str(
                "次の語は、基準となる日付を示さずに使わない。日付を示さずに使うと、文書が時間の経過とともに実情と合わなくなる。\n\n",
            );
            out.push_str(&format!("{words}\n\n"));
            out.push_str(
                "数を伴う相対の期間も同じである。「直近3ヶ月」「過去2年」「先週」は、\
                 読む時点によって指す範囲が変わる。\n\n\
                 時点に触れること自体は誤りではない。読む時点で意味が変わることが誤りである。\
                 触れる必要がある場合は、同じ文に西暦かバージョン番号を置いて係留する。\
                 「lindera 6.0.0 で確認した」は過去の事実であり、風化しない。\n\n\
                 上の語は、基準となる日付を文書が示す場合に使える。日付は括弧で囲んで、文書の冒頭、\
                 文書の末尾、その語の直後のいずれかに置く。冒頭では、タイトルの下に\
                 「（最終更新: 2026-12-06）」のような行を書くか、フロントマターの `date:` に書く。\
                 フロントマターの日付は括弧で囲まなくてよい。末尾では、最後の行に「（2026年12月6日時点）」と書く。語の直後では\
                 「直近（2026-12-06 時点）の3件を表示する」と書く。冒頭と末尾の日付には\
                 年と月を含める。年だけでは、文書の日付として扱われない。\n\n\
                 日付を示せる場合も、時点ではなく条件で書く形を優先する。条件は風化しない\
                 ためである。「現時点では A」ではなく「B の場合は A」とする。\n\n\
                 ## 身体の動作の像に寄った和語を使わない\n\n\
                 手で物を動かす像を持つ和語の動詞は、説明の文には粗い。\
                 この種類の語は AI らしさを強く印象づける。抽象の漢語を選ぶ。\n\n\
                 外す→除外する、落とす→除去する、拾う→検出する、\
                 寄せる→統一する、突き合わせる→照合する。\n\n\
                 一覧に無い語も同じ理由で避ける。\
                 迷ったときは、その語が手や体の動きを思わせるかを問う。\n\n\
                 ## 同じ対象は同じ語で呼ぶ\n\n\
                 一度決めた呼び方を文書の中で変えない。言い換えない。\
                 記号と対象の結び付きは慣習であって自然ではないため、\
                 読者は2つの語が同じものを指すと記号から判断できない。\n\n\
                 設定とコンフィグ、利用者とユーザー、閾値としきい値を混ぜない。\
                 語彙を豊かにしようとして言い換えると、読者は別の対象だと受け取る。\n\n\
                 ## 直前の段落の主題を名詞で繰り返さない\n\n\
                 段落の冒頭で前の段落の主題をもう一度名詞で書かない。\
                 この、その、これら で指す。読者は直前を保持したまま読み進める。\n\n\
                 指すものが一つに決まる位置でのみ使う。\
                 先行詞が解決できない指示詞は、名詞の再掲より悪い。\n\n\
                 ## 次の語はカタカナ語で書く\n\n\
                 同じ意味の漢語とカタカナ語のうち、プロの技術文書ではカタカナ語が優勢な組がある。\
                 AI の執筆は漢語の側を選ぶ。AI の執筆150件では「記録」が 34.7%、\
                 「版」が 24.0% の文書に現れ、プロの日本語訳693件ではそれぞれ 6.6%、2.9% である。\n\n\
                 記録→ログ、版→バージョン、道具→ツール。\n\n\
                 ここに無い語は置き換えない。仕様や設計が与えた語をそのまま使う。\
                 この指示を一般化すると、与えられた術語まで別の語に変わる。\n\n\
                 複合語の一部になっている漢語も置き換えない。\
                 「第3版」の「版」を「バージョン」にすると誤りになる。\
                 分野によって指す対象が変わる組も置き換えない。\n",
            );
        }
    }
    out
}

fn render_en(detail: Detail) -> String {
    let words = TIME_DEPENDENT_EN.join(", ");
    let mut out = String::from("# Constraints for this generation\n\n");
    match detail {
        Detail::Concise => {
            out.push_str(
                "- Introduce every list with a complete sentence; do not let it connect \
                 grammatically into the items.\n",
            );
            out.push_str("- Keep list items parallel in form.\n");
            out.push_str("- Do not end an enumeration with \"etc.\" or \"and so on\".\n");
            out.push_str("- Put three or more values of the same kind in a table.\n");
            out.push_str(&format!("- Do not use: {words}\n"));
            out.push_str(
                "- Anchor any reference to a moment with a year or a version in the same \
                 sentence. A time-dependent word may be used when its date is shown in parentheses \
                 at the beginning or end of the document, or directly after the word.\n",
            );
        }
        Detail::Balanced => {
            out.push_str(
                "- Introduce every list with a complete sentence; a lead-in that grammatically \
                 continues into the items breaks whenever an item is added or removed.\n",
            );
            out.push_str(
                "- Keep every item in a list parallel in form; do not mix sentence-ending items \
                 with noun-phrase items in the same list.\n",
            );
            out.push_str(
                "- Do not end an enumeration with \"etc.\" or \"and so on\"; state \
                 incompleteness in the lead-in instead.\n",
            );
            out.push_str(
                "- When a passage presents several values of the same kind, such as a \
                 comparison across items, the values before and after a change, or a breakdown, \
                 put the values in a table. In the prose, state only the values that the reader \
                 should remember and what the table contains. Leave one or two values in the \
                 sentence, without a table.\n",
            );
            out.push_str(
                "- The words below are time-dependent and make the document go stale. Do not \
                 use them unless the document shows the date that they are measured from.\n",
            );
            out.push_str(&format!("  {words}\n"));
            out.push_str(
                "- Write the condition rather than the moment: not \"currently A\" but \"A \
                 when B\".\n\
                 - Where a moment has to be named, anchor it with a year or a version in the \
                 same sentence. A time-dependent word may be used when its date is shown in \
                 parentheses at the beginning of the document, at the end of the document, or \
                 directly after the word.\n\
                 - Call one thing by the same name throughout; a reader cannot tell from the \
                 words alone that two of them denote the same thing.\n\
                 - Do not restate the previous paragraph's subject as a noun when a paragraph \
                 opens; point back to it instead.\n\
                 - Collect every source at the end of the document or of the chapter, never \
                 as a list in the middle of the prose.\n\
                 - Give a URL for every source that has one. A list the reader cannot follow \
                 to the original does not establish anything.\n\
                 - Where no URL exists, as for a book or a paid standard, identify the source \
                 by publisher and year.\n",
            );
        }
        Detail::Detailed => {
            out.push_str("## The lead paragraph\n\n");
            out.push_str(
                "The first paragraph makes the subject the subject and says what it is. \
                 Across 240 READMEs from notable open source, 78% carry a lead paragraph, 83% \
                 of those stay within 300 characters, and the median length is 121.\n\n\
                 It opens on none of background, intent or history. Across 831 lead \
                 paragraphs — READMEs, Rust RFCs, ADRs and the reference corpus — each of \
                 those three forms occurred zero times.\n\n",
            );
            out.push_str("## The writer's notes stay out\n\n");
            out.push_str(
                "The state of the work, what turned out to be true on trying it, and what is \
                 not done yet do not go in the body. The reader has no use for them, and a \
                 document serving more than one need at once serves neither reader well.\n\n\
                 Each kind has its place: a judgement that could have gone either way goes to \
                 the decision record, a figure you are unsure of or an option set aside to the \
                 task list.\n\n",
            );
            out.push_str("## The list lead-in\n\n");
            out.push_str(
                "Introduce every bulleted or numbered list with a sentence that stands on its \
                 own. A lead-in that ends with a preposition or a participle and grammatically \
                 continues into the items breaks, on its own, whenever an item is added or \
                 removed. A noun phrase followed by a colon is fine; a fragment that depends on \
                 the first item is not.\n\n",
            );
            out.push_str("## Parallel items\n\n");
            out.push_str(
                "Keep the grammatical ending of every item in one list the same. Mixing \
                 sentence-ending items with noun-phrase items in a single list makes the \
                 structure of the list hard to read at a glance.\n\n",
            );
            out.push_str("## Values of the same kind go in a table\n\n");
            out.push_str(
                "When a passage presents several values of the same kind, such as a comparison \
                 across items, the values before and after a change, or a breakdown, put the \
                 values in a table. In the prose, state only the values that the reader should \
                 remember and what the table contains.\n\n\
                 Leave one or two values in the sentence. A table is not made for them.\n\n",
            );
            out.push_str("## Cut the scaffolding\n\n");
            out.push_str(
                "Remove the words that hold a sentence up, and keep the words that carry \
                 its meaning. This is not compression: no term is coined to pack meaning \
                 into fewer characters.\n\n\
                 A hidden verb is a verb turned into a noun, which then needs a light verb \
                 to carry it. `conduct an analysis of the data` becomes `analyze the data`; \
                 `make a decision` becomes `decide`. The same move applies to `provide \
                 support for`, which becomes `support`.\n\n\
                 Leave a phrase alone where the shorter form changes the meaning. Read each \
                 one rather than replacing them by pattern.\n\n",
            );
            out.push_str("## Where the sources go\n\n");
            out.push_str(
                "Sources are collected at the end of the document or of the chapter, never \
                 as a list in the middle of the prose.\n\n\
                 Every source that has a URL carries a link to it. A list the reader cannot \
                 follow to the original does not establish anything. Where no URL exists, as \
                 for a book or a paid standard, the publisher and the year identify it.\n\n\
                 Separate first-hand sources from second-hand ones. Say so where the original \
                 was not read.\n\n",
            );
            out.push_str("## Material taken from others\n\n");
            out.push_str(
                "When work by others ships inside what you produce, give its origin, the \
                 name of its license and its copyright line. The ISC and MIT licenses make \
                 carrying the license text in every copy a condition, so naming the license \
                 alone does not satisfy them.\n\n\
                 Material used only for measurement or verification, and not redistributed, \
                 goes in a separate part. Mixing the two leaves the reader unable to tell \
                 what the notices apply to.\n\n",
            );
            out.push_str("## No trailing \"etc.\"\n\n");
            out.push_str(
                "Do not close an enumeration with \"etc.\" or \"and so on\". If the list is not \
                 exhaustive, say so in the lead-in instead.\n\n",
            );
            out.push_str("## Time-dependent words and their date\n\n");
            out.push_str(
                "Do not use the words below unless the document shows the date that they are \
                 measured from. Each one anchors the sentence to the moment it was written, so \
                 without that date the document goes stale as soon as that moment passes.\n\n",
            );
            out.push_str(&format!("{words}\n\n"));
            out.push_str(
                "A period counted from now behaves the same way. \"In the past three \
                 months\", \"over the last two years\", and \"last week\" cover a different \
                 span depending on when they are read.\n\n\
                 Naming a moment is not itself the error; meaning something different \
                 depending on when the sentence is read is. Where a moment has to be named, \
                 anchor it with a year or a version in the same sentence. \"Verified against \
                 lindera 6.0.0\" states a past fact and never goes stale.\n\n\
                 The words above may be used when the document shows the date that they are \
                 measured from. Put the date in parentheses at the beginning of the document, at \
                 the end of the document, or directly after the word. At the beginning, \
                 write a line under the title such as \"(Last updated: December 6, 2026)\", or a \
                 `date:` field in the front matter, which needs no parentheses. At the end, \
                 write \"(As of December 6, 2026)\" in the last line. After the word, write \"currently (as of December 2026)\". A date at the \
                 beginning or at the end contains a year and a month; a year alone does not \
                 date the document.\n\n\
                 Writing the condition rather than the moment remains the first choice, \
                 because a condition does not go out of date: not \"currently A\" but \"A \
                 when B\".\n\n\
                 ## One thing, the same name\n\n\
                 Once a name is chosen, keep it for the whole document. The link between a \
                 word and the thing it denotes is conventional, not natural, so a reader \
                 cannot tell from the words alone that two of them mean the same thing.\n\n\
                 Reaching for variety breaks the convention the reader is building. A \
                 document that calls the same value a threshold, a cutoff, and a limit asks \
                 the reader to decide whether three things or one are under discussion.\n\n\
                 ## Point back instead of restating\n\n\
                 When a paragraph opens, do not restate the previous paragraph's subject as a \
                 noun. Point back to it. The reader carries the previous paragraph forward, \
                 and a pointer is what tells them to.\n\n\
                 Use one only where it resolves to a single antecedent. A pointer with no \
                 resolvable referent is worse than the restatement it replaced.\n",
            );
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ja_contains_every_forbidden_word() {
        let out = render_ja(Detail::Balanced);
        for w in TIME_DEPENDENT_JA {
            assert!(out.contains(w), "missing {w} in:\n{out}");
        }
    }

    #[test]
    fn en_contains_every_forbidden_word() {
        let out = render_en(Detail::Balanced);
        for w in TIME_DEPENDENT_EN {
            assert!(out.contains(w), "missing {w} in:\n{out}");
        }
    }

    // 出典の到達可能性は check の規則にできない。出典の節を持つ人間の文書の
    // 32.1% が発火する。経緯は D-61 にある。生成の前に渡す指示として置く。
    // 考えの筋道を説明するドキュメントタイプでは、例と言い換えを求める。人間の文書では関係を
    // 示す単語のうち例示が 8.5% から 19.6% を占め、AI の文書では 0.0% である。
    // 手順書と参照には出さない。定型であることが求められる。
    // 凝縮は支えの単語を外す操作である。plainlanguage.gov の「隠れた動詞」に
    // 対応する形を挙げる。実測で人間より多い形だけを挙げる。
    #[test]
    fn detailed_asks_to_cut_the_scaffolding() {
        let ja = render_ja(Detail::Detailed);
        assert!(ja.contains("検査を行う"), "{ja}");
        assert!(ja.contains("凝縮"), "{ja}");
        let en = render_en(Detail::Detailed);
        assert!(en.contains("hidden verb"), "{en}");
    }

    #[test]
    fn 説明のドキュメントタイプには例と言い換えを求める() {
        let design = structure_for("design");
        assert!(design.contains("例"), "{design}");
        assert!(design.contains("言い換え"), "{design}");
        let howto = structure_for("howto");
        assert!(!howto.contains("言い換え"), "{howto}");
    }

    fn structure_for(id: &str) -> String {
        let dt = suikou_core::structure::doctypes()
            .get(id)
            .expect("ドキュメントタイプがある");
        render_structure(dt, Lang::Ja)
    }

    #[test]
    fn balanced_and_detailed_require_reachable_sources() {
        for d in [Detail::Balanced, Detail::Detailed] {
            let ja = render_ja(d);
            assert!(ja.contains("出典"), "{d:?} ja に出典の要件が無い");
            assert!(ja.contains("URL"), "{d:?} ja にリンクの要件が無い");
            let en = render_en(d);
            assert!(en.contains("source"), "{d:?} en に出典の要件が無い");
            assert!(en.contains("URL"), "{d:?} en にリンクの要件が無い");
        }
    }

    // 他者の素材を取り込む場合の表示。許諾そのものが条件として求める。
    #[test]
    fn detailed_requires_the_notice_for_borrowed_material() {
        assert!(render_ja(Detail::Detailed).contains("許諾"));
        assert!(render_en(Detail::Detailed).contains("licen"));
    }

    #[test]
    fn forbidden_words_present_at_every_detail_level() {
        for d in [Detail::Concise, Detail::Balanced, Detail::Detailed] {
            let ja = render_ja(d);
            let en = render_en(d);
            for w in TIME_DEPENDENT_JA {
                assert!(ja.contains(w), "{d:?} ja missing {w}");
            }
            for w in TIME_DEPENDENT_EN {
                assert!(en.contains(w), "{d:?} en missing {w}");
            }
        }
    }

    // 語彙・文構造系の指標は指示で変わらないと実測で分かっている。
    // brief が誤ってこれらを混入させていないことを確かめる。
    // 読者が同一性を判断する手掛かりを保つ指示。ja.mattr100 を動かすことを狙う。
    // 指標の名前は書かない。D-10 の区分は指標を書かないことであって、
    // その指標を動かす行動を書かないことではない。
    #[test]
    fn balanced_and_detailed_ask_for_one_name_per_thing() {
        for d in [Detail::Balanced, Detail::Detailed] {
            assert!(render_ja(d).contains("同じ対象は同じ語で呼ぶ"), "{d:?}");
            assert!(render_en(d).contains("same name"), "{d:?}");
        }
        assert!(!render_ja(Detail::Concise).contains("同じ対象は同じ語で呼ぶ"));
        assert!(!render_en(Detail::Concise).contains("same name"));
    }

    // 同じ意味の漢語とカタカナ語ではカタカナ語が優勢であるという実測に基づく指示。
    // 対応表のうち4組を渡す。AI の執筆150件での文書率はプロの日本語訳693件に対し、
    // 記録が 34.7% 対 6.6%、版が 24.0% 対 2.9% である。
    // 同じカタカナ語へ寄る検査と試験は渡さない。D-51 が分野による反転を記録している。
    #[test]
    fn balanced_and_detailed_prefer_katakana_over_kango() {
        for d in [Detail::Balanced, Detail::Detailed] {
            let ja = render_ja(d);
            for pair in ["記録→ログ", "版→バージョン", "道具→ツール"] {
                assert!(ja.contains(pair), "{d:?} に {pair} が無い");
            }
            assert!(!ja.contains("経路→パス"));
        }
        assert!(!render_ja(Detail::Concise).contains("記録→ログ"));
    }

    // 一覧→リストは渡さない。この組を含めた条件では ja.list_ratio が 0.2143 から
    // 0.3077 へ上がり、外した条件では 0.0000 になった。語彙の効果は両方に出る。
    // 指示に置いた語が出力の構造を誘導する。経緯は D-54 にある。
    #[test]
    fn the_katakana_instruction_omits_the_list_pair() {
        for d in [Detail::Concise, Detail::Balanced, Detail::Detailed] {
            assert!(!render_ja(d).contains("一覧→リスト"), "{d:?}");
            assert!(!render_ja(d).contains("一覧はリスト"), "{d:?}");
        }
    }

    // brief が挙げる組は、同梱の対応表に実在しなければならない。
    // 分岐→ブランチ は対応表から外れた。参照コーパス798件で漢語 35 に対し
    // カタカナ 21 であり、優勢でない。react が条件分岐の意味で29件使う。
    // 対応表だけを直して brief を直し忘れると、存在しない組を指示する。
    #[test]
    fn every_pair_in_the_brief_exists_in_the_table() {
        let table = suikou_core::register::katakana_pairs();
        for d in [Detail::Balanced, Detail::Detailed] {
            let ja = render_ja(d);
            let line = ja
                .lines()
                .find(|l| l.contains("記録→ログ"))
                .expect("カタカナ語の組を並べた行");
            let mut found = 0;
            for item in line.split(['、', '。']) {
                let Some((kango, kata)) = item.rsplit_once('→') else {
                    continue;
                };
                let kango = kango.trim().trim_start_matches(['-', ' ']);
                found += 1;
                assert_eq!(
                    table.get(kango).map(String::as_str),
                    Some(kata.trim()),
                    "{d:?} の {kango}→{kata} が対応表に無い"
                );
            }
            assert!(found >= 3, "{d:?} で組を {found} 件しか読めていない");
        }
    }

    // 対応表の外へ広がらないための境界。指示した4組の他に、仕様が与えた
    // 証票、指紋、切り戻しがトークン、ハッシュ、ロールバックへ置き換わった。
    #[test]
    fn the_katakana_instruction_states_its_boundary() {
        for d in [Detail::Balanced, Detail::Detailed] {
            assert!(render_ja(d).contains("ここに無い語は置き換えない"), "{d:?}");
        }
    }

    // 直前の段落の主題を名詞で繰り返さず指示詞で指す指示。
    // ja.demonstrative_per_1k を動かすことを狙う。
    #[test]
    fn balanced_and_detailed_ask_for_pointing_back() {
        for d in [Detail::Balanced, Detail::Detailed] {
            assert!(render_ja(d).contains("この"), "{d:?}");
            assert!(render_ja(d).contains("名詞で繰り返さない"), "{d:?}");
            assert!(render_en(d).to_lowercase().contains("point back"), "{d:?}");
        }
        assert!(!render_ja(Detail::Concise).contains("名詞で繰り返さない"));
    }

    // 英語の出力に日本語が混ざらない。render_ja と render_en は独立している。
    #[test]
    fn the_english_brief_holds_no_japanese_instruction() {
        for d in [Detail::Concise, Detail::Balanced, Detail::Detailed] {
            let en = render_en(d);
            assert!(!en.contains("同じ対象は同じ語で呼ぶ"), "{d:?}");
            assert!(!en.contains("名詞で繰り返さない"), "{d:?}");
        }
    }

    #[test]
    fn does_not_mention_vocabulary_or_structure_metrics() {
        let forbidden_ja = ["連用中止", "漢語率", "MATTR", "変動係数", "テ形接続"];
        let forbidden_en = ["MATTR", "renyo", "coefficient of variation", "kango"];
        for d in [Detail::Concise, Detail::Balanced, Detail::Detailed] {
            let ja = render_ja(d);
            let en = render_en(d);
            for w in forbidden_ja {
                assert!(!ja.contains(w), "{d:?} ja unexpectedly mentions {w}");
            }
            for w in forbidden_en {
                assert!(
                    !en.to_lowercase().contains(&w.to_lowercase()),
                    "{d:?} en unexpectedly mentions {w}"
                );
            }
        }
    }

    #[test]
    fn detail_level_changes_length() {
        let ja_concise = render_ja(Detail::Concise).len();
        let ja_balanced = render_ja(Detail::Balanced).len();
        let ja_detailed = render_ja(Detail::Detailed).len();
        assert!(ja_concise < ja_balanced, "{ja_concise} < {ja_balanced}");
        assert!(ja_balanced < ja_detailed, "{ja_balanced} < {ja_detailed}");

        let en_concise = render_en(Detail::Concise).len();
        let en_balanced = render_en(Detail::Balanced).len();
        let en_detailed = render_en(Detail::Detailed).len();
        assert!(en_concise < en_balanced, "{en_concise} < {en_balanced}");
        assert!(en_balanced < en_detailed, "{en_balanced} < {en_detailed}");
    }

    #[test]
    fn the_design_brief_recommends_numbered_headings() {
        let opts = |lang: &str, dt: Option<&str>| Options {
            profile: "oss".to_string(),
            lang: lang.to_string(),
            detail: "balanced".to_string(),
            doctype: dt.map(str::to_string),
        };
        let ja = run(opts("ja", Some("design"))).unwrap();
        assert!(ja.contains("見出しに節の番号"), "{ja}");
        let en = run(opts("en", Some("design"))).unwrap();
        assert!(en.contains("Number the section headings"), "{en}");
        assert!(!run(opts("ja", Some("howto")))
            .unwrap()
            .contains("見出しに節の番号"));
    }

    #[test]
    fn m2_m3_m4_are_left_out() {
        // M2（項目数）、M3（見出しの連番）、M4（手動番号）は指示がなくても
        // 起きないため brief に入れない。規則名や説明が出ないことで確かめる。
        for d in [Detail::Concise, Detail::Balanced, Detail::Detailed] {
            let ja = render_ja(d);
            assert!(!ja.contains("項目数"));
            assert!(!ja.contains("連番"));
            assert!(!ja.contains("手動で番号"));
        }
    }

    #[test]
    fn auto_lang_defaults_to_japanese() {
        assert_eq!(resolve_lang("auto").unwrap(), Lang::Ja);
    }

    #[test]
    fn unknown_lang_is_an_error() {
        assert!(resolve_lang("fr").is_err());
    }

    #[test]
    fn unknown_detail_is_an_error() {
        assert!(Detail::parse("verbose").is_err());
    }

    #[test]
    fn run_with_builtin_profile_succeeds() {
        let out = run(Options {
            profile: "oss".to_string(),
            lang: "en".to_string(),
            detail: "balanced".to_string(),
            doctype: None,
        })
        .unwrap();
        assert!(out.contains("currently"));
    }

    #[test]
    fn run_with_unknown_profile_fails() {
        let err = run(Options {
            profile: "no-such-profile".to_string(),
            lang: "ja".to_string(),
            detail: "balanced".to_string(),
            doctype: None,
        });
        assert!(err.is_err());
    }

    #[test]
    fn the_doctype_skeleton_precedes_the_constraints() {
        for (lang, spec, head) in [
            (Lang::Ja, "ja", "# 文書の組み立て"),
            (Lang::En, "en", "# Structure"),
        ] {
            let out = run(Options {
                profile: "oss".to_string(),
                lang: spec.to_string(),
                detail: "concise".to_string(),
                doctype: Some("design".to_string()),
            })
            .unwrap();
            // 書くべき形を先に示し、禁止はその後に置く。
            assert!(out.starts_with(head), "{lang:?}: {out}");
            for s in &suikou_core::structure::doctypes()["design"].sections {
                assert!(
                    out.contains(&s.names(lang)[0].to_string()),
                    "{lang:?} section"
                );
                assert!(out.contains(s.question(lang)), "{lang:?} question");
            }
            for line in writing_rules(lang).lines() {
                assert!(out.contains(line), "{lang:?} rule {line}");
            }
        }
    }

    #[test]
    fn without_a_doctype_the_output_is_unchanged() {
        let opts = |dt| Options {
            profile: "oss".to_string(),
            lang: "ja".to_string(),
            detail: "balanced".to_string(),
            doctype: dt,
        };
        assert_eq!(run(opts(None)).unwrap(), render_ja(Detail::Balanced));
        assert!(
            run(opts(Some("design".to_string()))).unwrap().len() > run(opts(None)).unwrap().len()
        );
    }

    // 禁止だけでなく、書く形を、役割と例文と効果を添えて示す。
    #[test]
    fn the_brief_shows_writing_samples_for_the_doctype() {
        let opts = |lang: &str, dt: Option<&str>| Options {
            profile: "oss".to_string(),
            lang: lang.to_string(),
            detail: "balanced".to_string(),
            doctype: dt.map(str::to_string),
        };
        let ja = run(opts("ja", Some("readme"))).unwrap();
        assert!(ja.contains("# 書き方の例"), "{ja}");
        assert!(
            ja.contains("- 該当する読者だけに向けて指示する: 「〜する場合は、〜してください。」"),
            "{ja}"
        );
        assert!(ja.contains("  例: プロキシを経由する場合は、"), "{ja}");
        assert!(ja.contains("  効果: 条件が文頭にあるため、"), "{ja}");
        // そのドキュメントタイプに固有の例を、共通の例より先に示す。
        let own = ja.find("〜する場合は、〜してください。").unwrap();
        let common = ja.find("「〜は、〜です。」").unwrap();
        assert!(own < common, "{ja}");
        let en = run(opts("en", Some("design"))).unwrap();
        assert!(en.contains("# Sentence patterns to draw on"), "{en}");
        assert!(en.contains("\"We could …\""), "{en}");
        assert!(en.contains("  Example: We could store"), "{en}");
        // 出力の量を抑えるため、例の数に上限がある。
        assert_eq!(ja.matches("\n  例: ").count(), MAX_SAMPLES, "{ja}");
        let mut detailed = opts("ja", Some("readme"));
        detailed.detail = "detailed".to_string();
        assert!(
            run(detailed).unwrap().matches("\n  例: ").count() > MAX_SAMPLES,
            "詳細な出力は、すべての例を示す"
        );
        // 例を示さないドキュメントタイプと、ドキュメントタイプの指定が無い場合は出さない。
        assert!(!run(opts("ja", Some("notice")))
            .unwrap()
            .contains("書き方の例"));
        assert!(!run(opts("ja", None)).unwrap().contains("書き方の例"));
    }

    // 見出しの典型も、文の例とは別の節で示す。
    #[test]
    fn the_brief_shows_heading_samples_for_the_doctype() {
        let opts = |lang: &str, dt: Option<&str>| Options {
            profile: "oss".to_string(),
            lang: lang.to_string(),
            detail: "balanced".to_string(),
            doctype: dt.map(str::to_string),
        };
        let ja = run(opts("ja", Some("howto"))).unwrap();
        assert!(ja.contains("# 見出しの例"), "{ja}");
        assert!(ja.contains("「前提条件」"), "{ja}");
        // 見出しの例は、文の例の後に置く。
        assert!(ja.find("# 書き方の例").unwrap() < ja.find("# 見出しの例").unwrap());
        // 形だけを計測した例は、具体的な見出しを付記する。
        let design = run(opts("ja", Some("design"))).unwrap();
        assert!(design.contains("「〜設計」（例: "), "{design}");
        let en = run(opts("en", Some("design"))).unwrap();
        assert!(en.contains("# Headings to draw on"), "{en}");
        assert!(en.contains("\"Motivation\""), "{en}");
        let section = ja.split("# 見出しの例").nth(1).unwrap();
        let section = section.split("\n# ").next().unwrap();
        assert!(section.matches("\n- ").count() <= MAX_HEADINGS, "{section}");
        assert!(!run(opts("ja", Some("notice")))
            .unwrap()
            .contains("見出しの例"));
        assert!(!run(opts("ja", None)).unwrap().contains("見出しの例"));
    }

    #[test]
    fn an_unknown_doctype_is_an_error() {
        let err = run(Options {
            profile: "oss".to_string(),
            lang: "ja".to_string(),
            detail: "balanced".to_string(),
            doctype: Some("no-such-type".to_string()),
        });
        assert!(err.is_err());
    }
    // スキルのドキュメントタイプでは、ドキュメントタイプに固有の注意を節の後に出す。
    #[test]
    fn skill_doctype_prints_its_authoring_notes() {
        let dt = suikou_core::structure::doctypes().get("skill").unwrap();
        let ja = render_structure(dt, Lang::Ja);
        assert!(ja.contains("500"), "{ja}");
        assert!(ja.contains("経緯"), "{ja}");
        let en = render_structure(dt, Lang::En);
        assert!(en.contains("500 lines"), "{en}");
    }
}
