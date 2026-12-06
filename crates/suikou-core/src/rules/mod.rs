//! M1 から M7。メンテナンス性の局所規則。
//!
//! ただし M3（`maint/numbered-heading`）と M6 の見出しに対する判定は
//! `crate::headings` にある。見出しを対象とする規則をそこへ集約してある。
//! `check_all` は M3 を返さない。
//!
//! この層は AI 臭さではなくメンテナンス性を根拠に持つ。AI 以前から存在する問題であり、
//! モデルの世代交代でも陳腐化しない。出典は Google developer documentation style guide。
//!
//! 人間コーパスの平均に合わせてはならない。箇条書きの導入文を正しく書いているのは
//! AWS S3 ユーザーガイドだけで、Linux kernel は不完全な導入が優勢だった。
//! 最良実践に合わせる。

use crate::lang::Lang;
use crate::markdown::{Block, BlockKind, Document};
use crate::report::{LocalFinding, Position, Severity};
use crate::tokenizer::Morphology;
use regex::Regex;
use std::collections::HashSet;
use std::sync::OnceLock;

pub const RULE_LIST_LEAD_IN: &str = "maint/list-lead-in";
pub const RULE_ITEM_COUNT: &str = "maint/item-count";
pub const RULE_NUMBERED_HEADING: &str = "maint/numbered-heading";
pub const RULE_MANUAL_NUMBER: &str = "maint/manual-number";
pub const RULE_PARALLEL_ITEMS: &str = "maint/parallel-items";
pub const RULE_TIME_DEPENDENT: &str = "maint/time-dependent";
pub const RULE_TRAILING_ETC: &str = "maint/trailing-etc";

/// M6。厳格版に絞る。new / now / future / existing を含めると偽陽性が多い。
pub const TIME_DEPENDENT_JA: &[&str] = &[
    "現在のところ",
    "現在は",
    "現在では",
    "現在でも",
    "現在も",
    "現在、",
    "現時点",
    "今後",
    "将来的に",
    "現行の",
    "最近",
    "近年",
    "直近",
    "先日",
    "従来",
    "当面",
];

/// M6 の英語版。語の一覧は `TIME_DEPENDENT_JA` と対になる。
/// `brief` サブコマンドが禁止語を列挙するとき、この一覧を正本として使う。
pub const TIME_DEPENDENT_EN: &[&str] = &[
    "currently",
    "presently",
    "eventually",
    "soon",
    "as of this writing",
    "at present",
    "in the future",
    "in the near future",
    "for now",
    // 書いた時点を起点にする語。日本語側の追加と対になる。
    "recently",
    "lately",
    "these days",
    "nowadays",
    "so far",
    "for the time being",
    "up to now",
];

/// M1。英語の導入文がこれらを含めば完全な導入とみなす。
/// 厳密には定形動詞の有無を見るべきだが、この判定だけで
/// AWS S3 ユーザーガイドと Linux kernel を分離できている。
pub const EN_LEAD_IN_MARKERS: &[&str] = &[
    "the following",
    "as follows",
    "these",
    "below",
    "steps",
    "following",
];

macro_rules! re {
    ($name:ident, $pat:expr) => {
        pub(crate) fn $name() -> &'static Regex {
            static R: OnceLock<Regex> = OnceLock::new();
            R.get_or_init(|| Regex::new($pat).unwrap())
        }
    };
}

re!(
    re_m2_ja,
    r"[0-9０-９一二三四五六七八九十]+\s*[つ個点種類]の\s*(?:理由|方法|ポイント|点|要素|ステップ|手順|方針|特徴|観点|側面|利点|欠点|課題|原則|要因|種類)|(?:以下|次)の\s*[0-9０-９一二三四五六七八九十]+\s*[つ個点]|[0-9０-９一二三四五六七八九十]+\s*[つ個]あ(?:る|ります)"
);
re!(
    re_m2_en,
    r"(?i)\b(two|three|four|five|six|seven|2|3|4|5|6|7)\s+(reasons|ways|steps|things|types|categories|benefits|points|factors|approaches|options|principles|rules|components|parts|key\s+\w+|main\s+\w+)\b"
);
re!(
    re_m3,
    r"^#{1,6}\s*(?:第?\s*[0-9０-９]+\s*[.．、)）章節]|[0-9０-９]+\s*[-–]\s)"
);
// M2 は数が前方参照しているときだけ当てる。
// 同じ文で列挙を済ませた文は、数を増やすならその文を書き換えることになり、壊れない。
// `無効化の方法は大きく分けて二つある。時間で切る方法と、変更を検知して切る方法である。`
// がその形である。
//
// 前方参照の兆候は3つある。
// 文に `以下` や `次の` があるか、リストか見出しが続くか、列挙の語が続くかである。
//
// 参照コーパス798件での M2 の発火168件を分類した結果が根拠である。
// マーカーを持たず地の文が続く81件のうち、列挙の語を持つものは3件だけであった。
// 残る78件は同じ文で解決している。経緯は D-45 にある。
re!(re_m2_forward_ja, r"以下|次の|次に|下記");
re!(re_m2_forward_en, r"(?i)\b(following|below|these)\b");
// 地の文で列挙を続ける語。これが続く場合は前方参照とみなす。
re!(
    re_m2_enum_ja,
    r"^\s*(?:第[一二三四五六七八九1-9１-９]|まず|最初に|一つ目|二つ目|1つ目|2つ目|ひとつは|もう(?:ひと|一)つ)"
);
re!(
    re_m2_enum_en,
    r"(?i)^\s*(?:first|second|third|the first|one is|another is|to begin)"
);
re!(re_m4, r"^\s*[-*+]\s+[0-9０-９]+\s*[.)．）、]\s");
re!(re_m7_ja, r"(?:など|等)[。、）\)]?\s*$");

/// 絶対の係留。これがある文では M6 を見送る。
///
/// 時点に触れること自体は誤りではない。読む時点で意味が変わることが誤りである。
/// 西暦、バージョン番号、`YYYY-MM` の形は、読む時点によらず同じ時点を指す。
/// 「lindera 6.0.0 で確認した」は過去形だが古びない。
///
/// この見送りが、「意図して時点に触れる場合は除く」という約束の運用形である。
/// 判断に委ねると検査できないため、係留の有無という形に落とす。
fn re_anchor() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(
            r"(?x)
            (19|20)\d{2}\s*(年|-|/)     # 西暦
          | v\d+\.\d+                 # v の付いたバージョン
          | \d+\.\d+\.\d+               # 3つ組のバージョン
          | (RFC|KEP|ADR|D-)\s*\d+       # 番号の付いた文書
        ",
        )
        .unwrap()
    })
}

const MONTH_NAME: &str = r"(?:Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)[a-z]*\.?";

fn date_pattern() -> String {
    format!(
        r"(?:(?:19|20)\d{{2}}\s*[-/年]\s*\d{{1,2}}|\b{MONTH_NAME}\s+(?:\d{{1,2}},?\s+)?(?:19|20)\d{{2}}|\b\d{{1,2}}\s+{MONTH_NAME}\s+(?:19|20)\d{{2}})"
    )
}

fn re_date() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(&date_pattern()).unwrap())
}

fn re_parenthesized_date() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(&format!(
            r"[（(][^（）()]*{}[^（）()]*[）)]",
            date_pattern()
        ))
        .unwrap()
    })
}

/// 文書の冒頭か末尾に、年と月を含む日付があるかどうか。
///
/// 日付があれば、読者は時点に依存する単語の基準をその日付から読み取れる。
/// 冒頭は、フロントマターと、標題の次の見出しより前のブロックとする。末尾は最後のブロックとする。
/// 本文のブロックでは、括弧の中の日付だけを対象とする。年だけの記載は日付として扱わない。
/// 経緯は D-105 と D-107 にある。
fn is_dated(doc: &Document) -> bool {
    if re_date().is_match(&doc.front_matter) {
        return true;
    }
    let lead_end = doc
        .blocks
        .iter()
        .enumerate()
        .position(|(i, b)| b.kind == BlockKind::Heading && i > 0)
        .unwrap_or(doc.blocks.len());
    doc.blocks[..lead_end]
        .iter()
        .chain(doc.blocks.last())
        .any(|b| re_parenthesized_date().is_match(&b.text))
}

/// 係留のない相対の期間。語の一覧では拾えない形をここで見る。
///
/// 「直近3ヶ月」「過去2年」「先週」は、読む時点によって指す範囲が変わる。
/// 数を伴うため、語の一覧に並べても網羅できない。
pub(crate) fn re_relative_period() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"(直近|過去|ここ|この)\s*[0-9０-９一二三四五六七八九十]+\s*(年|ヶ月|か月|箇月|週間|日間)|(先|今|来)(週|月|年度|年)")
            .unwrap()
    })
}

/// 英語の相対の期間。日本語側と対になる。
pub(crate) fn re_relative_period_en() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        Regex::new(r"(?i)\b((in|over|for|during)\s+the\s+(past|last)\s+\w+\s+(years?|months?|weeks?|days?)|(last|next)\s+(week|month|quarter|year))\b")
            .unwrap()
    })
}

/// M6 の日本語。語の一覧は `TIME_DEPENDENT_JA` を正本とし、そこから組み立てる。
/// 出現ごとに数えるため、`contains` ではなく正規表現にしてある。
pub(crate) fn re_m6_ja() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(&TIME_DEPENDENT_JA.join("|")).unwrap())
}
/// M6 の英語。語の一覧は `TIME_DEPENDENT_EN` を正本とし、そこから組み立てる。
pub(crate) fn re_m6_en() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(&format!(r"(?i)\b({})\b", TIME_DEPENDENT_EN.join("|"))).unwrap())
}
re!(re_m7_en, r"(?i)(etc\.|and so on|and more)\s*[.)]?\s*$");

/// M1 の導入文の分類。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeadIn {
    /// 完全な文、または体言＋コロン。
    Ok,
    /// 項目と文法的に結合している。
    Ng,
    /// 判定しない。
    Other,
}

pub fn classify_lead_in_ja(line: &str, morph: &dyn Morphology) -> LeadIn {
    let s = line.trim();
    if s.is_empty() {
        return LeadIn::Other;
    }
    let last = s.chars().last().unwrap();
    if matches!(last, '。' | '！' | '？') {
        return LeadIn::Ok;
    }
    if matches!(last, ':' | '：') {
        let core: String = s.chars().take(s.chars().count() - 1).collect();
        let toks = morph.tokenize(core.trim());
        return match toks.last() {
            Some(t) if t.is_taigen() => LeadIn::Ok,
            Some(_) => LeadIn::Ng,
            None => LeadIn::Other,
        };
    }
    let toks = morph.tokenize(s);
    match toks.last() {
        Some(t) if t.pos1 == "助詞" => LeadIn::Ng,
        Some(t) if (t.pos1 == "動詞" || t.pos1 == "助動詞") && t.cform.starts_with("連用形") => {
            LeadIn::Ng
        }
        _ => LeadIn::Other,
    }
}

pub fn classify_lead_in_en(line: &str) -> LeadIn {
    let s = line.trim();
    if s.is_empty() {
        return LeadIn::Other;
    }
    if s.ends_with(':') {
        let lower = s.to_lowercase();
        if EN_LEAD_IN_MARKERS.iter().any(|m| lower.contains(m)) {
            return LeadIn::Ok;
        }
        return LeadIn::Ng;
    }
    if s.ends_with('.') || s.ends_with('!') || s.ends_with('?') {
        return LeadIn::Ok;
    }
    LeadIn::Other
}

/// M5。項目末尾の形の分類。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemEnding {
    Kuten,
    Taigen,
    Yougen,
    Period,
    None,
    Other,
}

pub fn item_ending_ja(text: &str, morph: &dyn Morphology) -> ItemEnding {
    let t = text.trim();
    if t.is_empty() {
        return ItemEnding::Other;
    }
    if matches!(t.chars().last().unwrap(), '。' | '！' | '？') {
        return ItemEnding::Kuten;
    }
    match morph.tokenize(t).last() {
        Some(x) if x.is_taigen() => ItemEnding::Taigen,
        Some(_) => ItemEnding::Yougen,
        None => ItemEnding::Other,
    }
}

pub fn item_ending_en(text: &str) -> ItemEnding {
    let t = text.trim();
    if t.ends_with('.') || t.ends_with('!') || t.ends_with('?') {
        ItemEnding::Period
    } else {
        ItemEnding::None
    }
}

fn finding(rule: &str, sev: Severity, msg: &str, pos: Vec<Position>) -> Option<LocalFinding> {
    if pos.is_empty() {
        return None;
    }
    let total = pos.len();
    let kept: Vec<Position> = pos
        .into_iter()
        .take(crate::report::Report::MAX_POSITIONS_PER_RULE)
        .collect();
    let truncated = total - kept.len();
    Some(LocalFinding {
        rule_id: rule.to_string(),
        severity: sev,
        message: msg.to_string(),
        positions: kept,
        truncated,
    })
}

/// 一致した箇所ごとに Position を作る。1行に複数あっても取りこぼさない。
///
/// 取りこぼすと、指摘された一方だけを直した文書が `check --quiet` で再び落ちる。
/// 層ごとに lint と修正を往復させないという設計が、そこで崩れる。
/// 一致の位置を中心にした抜粋。
///
/// 行の先頭から一定数を切り出すと、離れた位置の一致では抜粋に一致が入らない。
/// 同じ行に複数の一致があると、まったく同じ抜粋が並んで、どれを直すのか分からない。
/// 実測では、1行に3件ある指摘で同じ60字が3回出ていた。
///
/// 一致そのものを先に示し、その周りを添える。
/// どの語を直すのかが分かるようにしたうえで、添える幅は狭く取る。
///
/// 幅は言語で変える。日本語は1文字あたりの情報量が多く、14字でほぼ一節になる。
/// 英語で同じ幅を取ると2語ほどにしかならないため、倍の幅を取る。
/// 幅は、旧来の固定60字とレポートの総量が並ぶ点に取った。
/// 一致そのものが入る分だけ、同じ量で伝わる中身が増える。
/// 参照コーパス60本での実測は、日本語の幅24で 68,936 字、14 で 61,447 字である。
/// RFC 60本では、英語の幅24で 60,189 字、20 で 58,597 字、旧来の形が 58,745 字であった。
pub(crate) fn excerpt_at(text: &str, start: usize, len: usize, lang: Lang) -> String {
    let chars: Vec<char> = text.chars().collect();
    let at = text[..start].chars().count();
    let hit: String = chars.iter().skip(at).take(len).collect();
    let context = context_at(text, start, len, lang);
    format!("{hit}｜{context}")
}

/// 一致の位置を中心にした前後の文。一致そのものは接頭に付けない。
///
/// 一致を接頭に付ける形は `excerpt_at` が担う。
/// `register` の指摘は語とその置き換え先を先に示すため、
/// 一致を二重に出さないようにこちらを使う。
pub(crate) fn context_at(text: &str, start: usize, len: usize, lang: Lang) -> String {
    let around = match lang {
        Lang::Ja => 14,
        Lang::En => 20,
    };
    let chars: Vec<char> = text.chars().collect();
    let at = text[..start].chars().count();
    let hit: String = chars.iter().skip(at).take(len).collect();
    let from = at.saturating_sub(around);
    let to = (at + len + around).min(chars.len());
    let before: String = chars[from..at].iter().collect();
    let after: String = chars[at + len..to].iter().collect();
    let head = if from > 0 { "…" } else { "" };
    let tail = if to < chars.len() { "…" } else { "" };
    format!("{head}{before}{hit}{after}{tail}")
}

/// 係留の無い文の中の一致だけを位置にする。
///
/// 係留は文ごとに見る。同じ段落の別の文が年号を持っていても、
/// この文が時点に依存することは変わらない。
pub(crate) fn pos_of_unanchored_matches(b: &Block, re: &Regex, lang: Lang) -> Vec<Position> {
    let ends = sentence_ends(&b.text, lang);
    re.find_iter(&b.text)
        .filter(|m| {
            let (from, to) = enclosing_sentence(&ends, m.start(), b.text.len());
            !re_anchor().is_match(&b.text[from..to])
        })
        .map(|m| Position {
            line: b.line,
            column: b.text[..m.start()].chars().count() + 1,
            text: excerpt_at(&b.text, m.start(), m.as_str().chars().count(), lang),
        })
        .collect()
}

/// 文の終わりのバイト位置。区切りの記号を含めた位置を返す。
fn sentence_ends(text: &str, lang: Lang) -> Vec<usize> {
    text.char_indices()
        .filter(|(_, c)| match lang {
            Lang::Ja => matches!(c, '。' | '！' | '？'),
            Lang::En => matches!(c, '.' | '!' | '?'),
        })
        .map(|(i, c)| i + c.len_utf8())
        .collect()
}

fn enclosing_sentence(ends: &[usize], at: usize, len: usize) -> (usize, usize) {
    let from = ends.iter().rev().find(|e| **e <= at).copied().unwrap_or(0);
    let to = ends.iter().find(|e| **e > at).copied().unwrap_or(len);
    (from, to)
}

/// 見出しの階層。`#` の数を返す。
fn heading_level(raw: &str) -> usize {
    raw.trim_start().chars().take_while(|c| *c == '#').count()
}

/// 数が前方参照しているかどうか。M2 を当てるかの判定に使う。
///
/// 数を述べた文が、別の場所にある項目を指している場合に当てる。
/// 項目とこの文は別々に編集できるため、項目を増減すると本文が合わなくなる。
///
/// 同じ文で列挙を済ませた文には当てない。
/// 数を増やすならその文自体を書き換えることになり、合わなくなる余地がない。
fn m2_forward_reference(doc: &Document, bi: usize, b: &Block, lang: Lang) -> bool {
    let forward = match lang {
        Lang::Ja => re_m2_forward_ja(),
        Lang::En => re_m2_forward_en(),
    };
    // 文そのものが後続を約束している。
    if forward.is_match(&b.text) {
        return true;
    }
    let Some(next) = doc.blocks.get(bi + 1) else {
        return false;
    };
    match next.kind {
        // 箇条書きと表は、この文とは別に編集できる構造である。
        BlockKind::ListItem | BlockKind::Table => true,
        // 見出しは、今いる節の内側にあるものだけを数える。
        //
        // 数が指せるのは自分の節の中のものだけである。
        // 兄弟の見出しが続くのは、その節が終わっただけであり、
        // 数がその見出しを指しているわけではない。
        //
        // この区別を入れる前は、節の最後の段落に数があると必ず発火した。
        // 参照コーパスでの件数は、節の中が1件、兄弟が1件で差が出ない。
        // 根拠は件数ではなく、数が指せる範囲である。経緯は D-48 にある。
        BlockKind::Heading => {
            let here = doc.blocks[..bi]
                .iter()
                .rev()
                .find(|b| b.kind == BlockKind::Heading)
                .map(|b| heading_level(&b.raw));
            match here {
                Some(level) => heading_level(&next.raw) > level,
                // 見出しの前にある段落は、どの節にも属さない。
                None => true,
            }
        }
        BlockKind::Prose => {
            let enumerate = match lang {
                Lang::Ja => re_m2_enum_ja(),
                Lang::En => re_m2_enum_en(),
            };
            enumerate.is_match(&next.text)
        }
        _ => false,
    }
}

fn pos_of_matches(b: &Block, re: &Regex, lang: Lang) -> Vec<Position> {
    re.find_iter(&b.text)
        .map(|m| Position {
            line: b.line,
            column: b.text[..m.start()].chars().count() + 1,
            text: excerpt_at(&b.text, m.start(), m.as_str().chars().count(), lang),
        })
        .collect()
}

pub(crate) fn pos_of(b: &Block) -> Position {
    Position {
        line: b.line,
        column: 1,
        text: b.text.chars().take(60).collect(),
    }
}

/// 本文の局所規則をまとめて当てる。
///
/// **M3（`maint/numbered-heading`）は返さない。** 見出しだけに当たる規則であり、
/// `crate::headings::check_numbered` が返す。この関数の結果だけを見る呼び出しは
/// M3 を取りこぼす。`check::evaluate` は双方を呼ぶ。
///
/// M6（`maint/time-dependent`）は返す。見出しの分は
/// `crate::headings::time_dependent_positions` から受け取り、本文の分と合わせて
/// 1件の指摘に束ねる。識別子ごとに `LocalFinding` を1件に保つためである。
pub fn check_all(doc: &Document, lang: Lang, morph: &dyn Morphology) -> Vec<LocalFinding> {
    let mut out = Vec::new();
    let mut m1 = Vec::new();
    let mut m5 = Vec::new();
    let mut m4 = Vec::new();
    let mut m7 = Vec::new();

    for group in doc.list_blocks() {
        let first = group[0];
        if let Some(before) = doc.block_before(first.line) {
            if before.kind == BlockKind::Prose {
                let kind = match lang {
                    Lang::Ja => classify_lead_in_ja(&before.text, morph),
                    Lang::En => classify_lead_in_en(&before.text),
                };
                if kind == LeadIn::Ng {
                    m1.push(pos_of(before));
                }
            }
        }
        if group.len() >= 2 {
            let kinds: HashSet<ItemEnding> = group
                .iter()
                .map(|b| match lang {
                    Lang::Ja => item_ending_ja(&b.text, morph),
                    Lang::En => item_ending_en(&b.text),
                })
                .collect();
            if kinds.len() > 1 {
                m5.push(pos_of(first));
            }
        }
        for b in &group {
            if re_m4().is_match(&b.raw) {
                m4.push(pos_of(b));
            }
            let m7hit = match lang {
                Lang::Ja => re_m7_ja().is_match(b.text.trim()),
                Lang::En => re_m7_en().is_match(b.text.trim()),
            };
            if m7hit {
                m7.push(pos_of(b));
            }
        }
    }

    let mut m2 = Vec::new();
    let mut m6 = Vec::new();
    for (bi, b) in doc.blocks.iter().enumerate() {
        if b.kind == BlockKind::Prose {
            if m2_forward_reference(doc, bi, b, lang) {
                m2.extend(pos_of_matches(
                    b,
                    match lang {
                        Lang::Ja => re_m2_ja(),
                        Lang::En => re_m2_en(),
                    },
                    lang,
                ));
            }
            if match lang {
                Lang::Ja => re_m7_ja().is_match(b.text.trim()),
                Lang::En => re_m7_en().is_match(b.text.trim()),
            } {
                m7.push(pos_of(b));
            }
        }
        // 絶対の係留がある文は見送る。時点に触れること自体は誤りではない。
        //
        // 見出しはここで見ない。見出しの判定は `headings` が持ち、位置だけを受け取る。
        // 規則の識別子ごとに `LocalFinding` を1件に保つためである。2件返すと
        // `report.rs` の `to_markdown` が説明文を二度出し、位置の上限も producer ごとになる。
        if b.kind != BlockKind::Heading {
            let (words, period) = match lang {
                Lang::Ja => (re_m6_ja(), re_relative_period()),
                Lang::En => (re_m6_en(), re_relative_period_en()),
            };
            m6.extend(pos_of_unanchored_matches(b, words, lang));
            m6.extend(pos_of_unanchored_matches(b, period, lang));
        }
    }
    m6.extend(crate::headings::time_dependent_positions(doc, lang));
    // 「直近3ヶ月」は語の一覧と期間の型の両方に当たる。
    // 同じ位置を二度示すと、直す側は同じ箇所を二度読むことになる。
    m6.sort_by_key(|p| (p.line, p.column));
    m6.dedup_by_key(|p| (p.line, p.column));
    if is_dated(doc) {
        m6.clear();
    }

    out.extend(finding(
        RULE_LIST_LEAD_IN,
        Severity::Info,
        "箇条書きの導入文が項目と文法的に結合している。項目を増減すると壊れる",
        m1,
    ));
    out.extend(finding(
        RULE_ITEM_COUNT,
        Severity::Error,
        "地の文に項目数を書いている。項目を増減すると本文が合わなくなる",
        m2,
    ));
    out.extend(finding(
        RULE_MANUAL_NUMBER,
        Severity::Error,
        "箇条書きの項目に手動で番号を書いている",
        m4,
    ));
    out.extend(finding(
        RULE_PARALLEL_ITEMS,
        Severity::Info,
        "同じ箇条書きの中で項目の末尾の形が揃っていない",
        m5,
    ));
    out.extend(finding(
        RULE_TIME_DEPENDENT,
        Severity::Info,
        "時点に依存する語を使っている。文書が古びる",
        m6,
    ));
    out.extend(finding(
        RULE_TRAILING_ETC,
        Severity::Error,
        "列挙が「など」で終わっている。網羅的でないことは導入文で示す",
        m7,
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokenizer::FakeMorphology;

    fn morph() -> FakeMorphology {
        FakeMorphology::from_spec(
            "以下|名詞|普通名詞||漢 の|助詞|格助詞||和 目的|名詞|普通名詞||漢 \
             で|助詞|格助詞||和 使い|動詞|一般|連用形-一般|和 ます|助動詞||終止形-一般|和 \
             手順|名詞|普通名詞||漢 は|助詞|係助詞||和 次|名詞|普通名詞||漢 \
             とおり|名詞|普通名詞||和 検証|名詞|普通名詞||漢 する|動詞|非自立可能|終止形-一般|和",
        )
    }

    #[test]
    fn lead_in_complete_sentence_is_ok() {
        assert_eq!(
            classify_lead_in_ja("手順は次のとおり。", &morph()),
            LeadIn::Ok
        );
    }

    #[test]
    fn lead_in_taigen_colon_is_ok() {
        assert_eq!(classify_lead_in_ja("手順:", &morph()), LeadIn::Ok);
    }

    #[test]
    fn lead_in_particle_ending_is_ng() {
        assert_eq!(classify_lead_in_ja("以下の目的で", &morph()), LeadIn::Ng);
    }

    #[test]
    fn en_lead_in_bare_colon_is_ng() {
        assert_eq!(
            classify_lead_in_en("Use the reload command to:"),
            LeadIn::Ng
        );
    }

    #[test]
    fn en_lead_in_with_marker_is_ok() {
        assert_eq!(
            classify_lead_in_en("Apply the change by doing the following:"),
            LeadIn::Ok
        );
    }

    // M2 は数が前方参照しているときだけ当てる。
    // 兆候は、文に 以下 や 次の があるか、別に編集できる構造が続くか、列挙の語が続くかである。
    #[test]
    fn detects_item_count_when_a_list_follows() {
        let d = Document::parse("よくある失敗は3つある。\n\n- 一つ目\n- 二つ目\n");
        let f = check_all(&d, Lang::Ja, &morph());
        assert!(f.iter().any(|x| x.rule_id == RULE_ITEM_COUNT));
    }

    // `main` と `key` を挟んだ形も、後続の項目の数を本文に固定する。参照実装と同じ範囲である。
    #[test]
    fn detects_an_english_item_count_with_main_or_key() {
        for src in [
            "There are three main approaches:\n\n- one\n- two\n- three\n",
            "The following two key questions remain.\n",
        ] {
            let f = check_all(&Document::parse(src), Lang::En, &morph());
            assert!(f.iter().any(|x| x.rule_id == RULE_ITEM_COUNT), "{src}");
        }
    }

    // 箇条書きの項目の中の時点に依存する単語も検出する。参照実装は箇条書きの行を対象から除く。
    #[test]
    fn detects_a_time_dependent_word_inside_a_list_item() {
        let d = Document::parse("次の値を設定する。\n\n- 現時点の値を確認する\n- 値を変更する\n");
        let f = check_all(&d, Lang::Ja, &morph());
        assert!(f.iter().any(|x| x.rule_id == RULE_TIME_DEPENDENT));
    }

    #[test]
    fn detects_item_count_when_the_sentence_promises_a_list() {
        let d = Document::parse("以下の3つの方法がある。\n");
        let f = check_all(&d, Lang::Ja, &morph());
        assert!(f.iter().any(|x| x.rule_id == RULE_ITEM_COUNT));
    }

    // 数が指せるのは自分の節の中のものだけである。
    #[test]
    fn detects_item_count_when_a_subheading_follows() {
        let d =
            Document::parse("## 名前\n\n命名の規則は3つある。\n\n### 第一の規則\n\n本文である。\n");
        let f = check_all(&d, Lang::Ja, &morph());
        assert!(f.iter().any(|x| x.rule_id == RULE_ITEM_COUNT));
    }

    // 兄弟の見出しが続くのは、その節が終わっただけである。
    // 節の最後の段落に数があると必ず発火する形を避ける。
    #[test]
    fn a_count_before_a_sibling_heading_is_not_reported() {
        let d = Document::parse(
            "## 状況\n\n遅れていた部分は3つある。\n\n## ライセンス\n\nMIT である。\n",
        );
        let f = check_all(&d, Lang::Ja, &morph());
        assert!(!f.iter().any(|x| x.rule_id == RULE_ITEM_COUNT));
    }

    #[test]
    fn detects_item_count_when_prose_enumerates() {
        let d = Document::parse(
            "必要なステップは2つある。\n\n第一に、設定を書く。\n\n第二に、適用する。\n",
        );
        let f = check_all(&d, Lang::Ja, &morph());
        assert!(f.iter().any(|x| x.rule_id == RULE_ITEM_COUNT));
    }

    // 同じ文で列挙を済ませた文には当てない。
    // 数を増やすならその文自体を書き換えることになり、合わなくなる余地がない。
    #[test]
    fn a_self_contained_count_is_not_reported() {
        let d = Document::parse(
            "無効化の方法は大きく分けて二つある。時間で切る方法と、変更を検知して切る方法である。\n\n\
             時間で切る方法は実装が簡単である。\n",
        );
        let f = check_all(&d, Lang::Ja, &morph());
        assert!(!f.iter().any(|x| x.rule_id == RULE_ITEM_COUNT));
    }

    #[test]
    fn a_count_at_the_end_of_a_document_is_not_reported() {
        let d = Document::parse("よくある失敗は3つある。\n");
        let f = check_all(&d, Lang::Ja, &morph());
        assert!(!f.iter().any(|x| x.rule_id == RULE_ITEM_COUNT));
    }

    #[test]
    fn detects_manual_number_in_bullet() {
        let d = Document::parse("導入である。\n\n- 1. 最初\n- 2. 次\n");
        let f = check_all(&d, Lang::Ja, &morph());
        assert!(f.iter().any(|x| x.rule_id == RULE_MANUAL_NUMBER));
    }

    #[test]
    fn detects_mixed_item_endings() {
        let d = Document::parse("導入である。\n\n- 構文を検証する。\n- サービスを再読み込み\n");
        let f = check_all(&d, Lang::Ja, &morph());
        assert!(f.iter().any(|x| x.rule_id == RULE_PARALLEL_ITEMS));
    }

    #[test]
    fn list_conventions_that_human_documents_break_as_often_are_reported_as_info() {
        let lead_in = Document::parse("以下の目的で使います:\n\n- 検証\n- 手順\n");
        let uneven =
            Document::parse("導入である。\n\n- 構文を検証する。\n- サービスを再読み込み\n");
        for (doc, rule) in [(lead_in, RULE_LIST_LEAD_IN), (uneven, RULE_PARALLEL_ITEMS)] {
            let found = check_all(&doc, Lang::Ja, &morph());
            let finding = found.iter().find(|x| x.rule_id == rule).expect(rule);
            assert_eq!(finding.severity, Severity::Info, "{rule}");
        }
    }

    #[test]
    fn words_relative_to_an_operation_are_not_time_dependent() {
        for src in [
            "アプリケーションは新しいファイルへ書き始める。\n",
            "既存の設定は残る。\n",
        ] {
            let f = check_all(&Document::parse(src), Lang::Ja, &morph());
            assert!(!f.iter().any(|x| x.rule_id == RULE_TIME_DEPENDENT), "{src}");
        }
    }

    #[test]
    fn a_word_that_points_at_whatever_is_newest_when_read_is_not_time_dependent() {
        let ja = Document::parse("最新のリリースへ更新する。\n");
        let f = check_all(&ja, Lang::Ja, &morph());
        assert!(!f.iter().any(|x| x.rule_id == RULE_TIME_DEPENDENT));
        for src in [
            "Update to the latest release of the tool.\n",
            "Install only when the release is newer than the installed one.\n",
            "The newest entry is listed at the top.\n",
        ] {
            let f = check_all(&Document::parse(src), Lang::En, &morph());
            assert!(!f.iter().any(|x| x.rule_id == RULE_TIME_DEPENDENT), "{src}");
        }
    }

    #[test]
    fn genzai_that_points_at_the_time_of_an_operation_is_not_time_dependent() {
        for src in [
            "現在選択されている行を削除する。\n",
            "現在の値を返す。\n",
            "現在時刻をミリ秒で返す。\n",
        ] {
            let f = check_all(&Document::parse(src), Lang::Ja, &morph());
            assert!(!f.iter().any(|x| x.rule_id == RULE_TIME_DEPENDENT), "{src}");
        }
    }

    #[test]
    fn genzai_that_points_at_the_time_of_writing_is_time_dependent() {
        for src in [
            "現在のところ、この形式には対応していない。\n",
            "この形式は現在は未対応である。\n",
            "現在、この API は2つの型を持つ。\n",
            "現在では別の方式が使われる。\n",
            "この制限は現在も残る。\n",
        ] {
            let f = check_all(&Document::parse(src), Lang::Ja, &morph());
            assert!(f.iter().any(|x| x.rule_id == RULE_TIME_DEPENDENT), "{src}");
        }
    }

    #[test]
    fn a_word_for_the_order_of_processing_is_not_time_dependent() {
        let d = Document::parse("ジョブを順次実行する。\n");
        let f = check_all(&d, Lang::Ja, &morph());
        assert!(!f.iter().any(|x| x.rule_id == RULE_TIME_DEPENDENT));
    }

    #[test]
    fn a_time_dependent_word_is_reported_as_information() {
        let d = Document::parse("今後の版では挙動が変わる。\n");
        let f = check_all(&d, Lang::Ja, &morph());
        let t = f.iter().find(|x| x.rule_id == RULE_TIME_DEPENDENT).unwrap();
        assert_eq!(t.severity, Severity::Info);
    }

    #[test]
    fn detects_time_dependent_words() {
        let d = Document::parse("現時点の実装では反映されない。\n");
        let f = check_all(&d, Lang::Ja, &morph());
        assert!(f.iter().any(|x| x.rule_id == RULE_TIME_DEPENDENT));
    }

    // 語の一覧では拾えない相対の期間。数を伴うため列挙できない。
    #[test]
    fn detects_a_relative_period() {
        for src in [
            "直近3ヶ月でリクエスト数が倍になった。\n",
            "過去2年の運用で問題は出ていない。\n",
            "先週の計測では収まっていた。\n",
        ] {
            let d = Document::parse(src);
            let f = check_all(&d, Lang::Ja, &morph());
            assert!(
                f.iter().any(|x| x.rule_id == RULE_TIME_DEPENDENT),
                "拾えていない: {src}"
            );
        }
    }

    // 本文と見出しの双方に対象語があっても、指摘は1件に束ねる。
    // 2件返すと `report.rs` の `to_markdown` が説明文を二度出し、
    // 位置の上限 MAX_POSITIONS_PER_RULE が producer ごとになる。
    #[test]
    fn time_dependent_findings_from_prose_and_headings_are_one() {
        let d = Document::parse("## 現時点の構成\n\n今後の版では挙動が変わる。\n");
        let f = check_all(&d, Lang::Ja, &morph());
        let n = f
            .iter()
            .filter(|x| x.rule_id == RULE_TIME_DEPENDENT)
            .count();
        assert_eq!(n, 1, "{f:?}");
        let t = f.iter().find(|x| x.rule_id == RULE_TIME_DEPENDENT).unwrap();
        assert_eq!(t.positions.len(), 2, "{t:?}");
    }

    // 絶対の係留がある文は見送る。時点に触れること自体は誤りではない。
    #[test]
    fn an_absolute_anchor_suppresses_the_finding() {
        for src in [
            "lindera 6.0.0 で現時点の素性の順序を確認した。\n",
            "2026年3月の計測では、直近3ヶ月で倍になっていた。\n",
            "RFC 7322 は現在も必須の節を定めている。\n",
        ] {
            let d = Document::parse(src);
            let f = check_all(&d, Lang::Ja, &morph());
            assert!(
                !f.iter().any(|x| x.rule_id == RULE_TIME_DEPENDENT),
                "係留があるのに発火した: {src}"
            );
        }
    }

    // 係留は文ごとに見る。同じ段落の別の文の係留を借りてはならない。
    #[test]
    fn an_anchor_does_not_carry_to_another_sentence() {
        let d = Document::parse("2026年に計測した。現時点の実装では反映されない。\n");
        let f = check_all(&d, Lang::Ja, &morph());
        let t = f.iter().find(|x| x.rule_id == RULE_TIME_DEPENDENT).unwrap();
        assert_eq!(t.positions.len(), 1, "{:?}", t.positions);
    }

    #[test]
    fn an_anchor_does_not_carry_to_another_block() {
        let d = Document::parse("2026年に計測した。\n\n現時点の実装では反映されない。\n");
        let f = check_all(&d, Lang::Ja, &morph());
        assert!(f.iter().any(|x| x.rule_id == RULE_TIME_DEPENDENT));
    }

    fn fires_m6(src: &str) -> bool {
        let d = Document::parse(src);
        check_all(&d, Lang::Ja, &morph())
            .iter()
            .any(|x| x.rule_id == RULE_TIME_DEPENDENT)
    }

    // 時点に依存する単語は、基準になる日付が読者に示されていれば報告しない。
    // 日付の位置は、単語の直後の括弧、文書の冒頭、文書の末尾のいずれかとする。
    #[test]
    fn a_time_dependent_word_without_a_date_is_reported() {
        assert!(fires_m6("# 題\n\n履歴から直近の3件を表示する。\n"));
    }

    #[test]
    fn a_date_in_parentheses_after_the_word_suppresses_the_finding() {
        assert!(!fires_m6(
            "# 題\n\n直近（2026-12-06 時点）の3件を表示する。\n"
        ));
        assert!(!fires_m6(
            "# 題\n\n現在（2026年12月）は gzip で圧縮する。\n"
        ));
    }

    #[test]
    fn a_date_at_the_beginning_of_the_document_suppresses_the_finding() {
        assert!(!fires_m6(
            "# 題\n\n（最終更新: 2026-12-06）\n\n## 概要\n\n現在は gzip で圧縮する。\n\n## 今後の予定\n\n検討する。\n"
        ));
        assert!(!fires_m6(
            "---\ntitle: 題\ndate: 2026-12-06\n---\n# 題\n\n概要である。\n\n## 節\n\n現在は gzip で圧縮する。\n"
        ));
    }

    #[test]
    fn a_date_at_the_end_of_the_document_suppresses_the_finding() {
        assert!(!fires_m6(
            "# 題\n\n概要である。\n\n## 節\n\n現在は gzip で圧縮する。\n\n（2026年12月6日時点）\n"
        ));
    }

    // 冒頭と末尾の日付は、括弧の中にある場合だけ文書の日付として扱う。
    // 本文の文に偶然含まれる日付は、単語の基準にならない。
    #[test]
    fn a_date_outside_parentheses_does_not_date_the_document() {
        assert!(fires_m6(
            "# 題\n\n最終更新: 2026-12-06\n\n## 概要\n\n現在は gzip で圧縮する。\n\n## 終わり\n\n以上である。\n"
        ));
        assert!(fires_m6(
            "# 題\n\n概要である。\n\n## 節\n\n現在は gzip で圧縮する。\n\n## 予定\n\n閾値は、2026 年 1 月の 4 週間のテスト運用で判断する。\n"
        ));
    }

    // 文書の途中の節にある日付は、ほかの文の基準にならない。年だけの記載も日付として扱わない。
    #[test]
    fn a_date_in_the_middle_or_a_bare_year_does_not_date_the_document() {
        assert!(fires_m6(
            "# 題\n\n概要である。\n\n## 節\n\n2026-12-06 に計測した。\n\n## 別の節\n\n現在は gzip で圧縮する。\n\n## 終わり\n\n以上である。\n"
        ));
        assert!(fires_m6("# 題\n\n2026 年版の資料である。\n\n## 節\n\n現在は gzip で圧縮する。\n\n## 終わり\n\n以上である。\n"));
    }

    #[test]
    fn an_english_date_at_the_beginning_suppresses_the_finding() {
        let d = Document::parse("# Title\n\n(Last updated: December 6, 2026)\n\n## Design\n\nThe tool currently compresses with gzip.\n\n## End\n\nDone.\n");
        assert!(!check_all(&d, Lang::En, &morph())
            .iter()
            .any(|x| x.rule_id == RULE_TIME_DEPENDENT));
    }

    // 語の一覧と期間の型が同じ箇所に当たっても、示す位置はひとつとする。
    #[test]
    fn an_overlapping_match_is_reported_once() {
        let d = Document::parse("直近3ヶ月で負荷が上がった。\n");
        let f = check_all(&d, Lang::Ja, &morph());
        let t = f.iter().find(|x| x.rule_id == RULE_TIME_DEPENDENT).unwrap();
        assert_eq!(t.positions.len(), 1, "{:?}", t.positions);
    }

    // 小数をバージョン番号と取り違えてはならない。「2.5倍」は係留ではない。
    #[test]
    fn a_decimal_is_not_an_anchor() {
        let d = Document::parse("直近3ヶ月で約2.5倍に増加した。\n");
        let f = check_all(&d, Lang::Ja, &morph());
        assert!(f.iter().any(|x| x.rule_id == RULE_TIME_DEPENDENT));
    }

    #[test]
    fn detects_a_relative_period_en() {
        let d = Document::parse("Requests doubled over the past three months.\n");
        let f = check_all(&d, Lang::En, &morph());
        assert!(f.iter().any(|x| x.rule_id == RULE_TIME_DEPENDENT));
    }

    #[test]
    fn an_anchor_suppresses_the_finding_en() {
        let d = Document::parse("Measured on 2026-03-01, requests doubled recently.\n");
        let f = check_all(&d, Lang::En, &morph());
        assert!(!f.iter().any(|x| x.rule_id == RULE_TIME_DEPENDENT));
    }

    #[test]
    fn detects_trailing_etc_en() {
        let d = Document::parse("Errors include braces, unknown keys, etc.\n");
        let f = check_all(&d, Lang::En, &morph());
        assert!(f.iter().any(|x| x.rule_id == RULE_TRAILING_ETC));
    }

    #[test]
    fn clean_document_produces_no_findings() {
        let d = Document::parse("手順は次のとおり。\n\n- 構文を検証する。\n- ログを確認する。\n");
        let f = check_all(&d, Lang::Ja, &morph());
        assert!(f.is_empty(), "{f:?}");
    }

    #[test]
    fn counts_every_occurrence_on_one_line() {
        // 1行に2語あるとき、2件として位置を持つ。列が異なる。
        let d = Document::parse("現時点の実装は、今後の版で変わる。\n");
        let f = check_all(&d, Lang::Ja, &morph());
        let t = f.iter().find(|x| x.rule_id == RULE_TIME_DEPENDENT).unwrap();
        assert_eq!(t.positions.len(), 2, "{:?}", t.positions);
        assert_ne!(t.positions[0].column, t.positions[1].column);
    }

    #[test]
    fn truncates_positions_at_the_cap() {
        let mut src = String::new();
        for _ in 0..30 {
            src.push_str("現時点の実装では反映されない。\n\n");
        }
        let d = Document::parse(&src);
        let f = check_all(&d, Lang::Ja, &morph());
        let t = f.iter().find(|x| x.rule_id == RULE_TIME_DEPENDENT).unwrap();
        assert_eq!(
            t.positions.len(),
            crate::report::Report::MAX_POSITIONS_PER_RULE
        );
        assert_eq!(t.truncated, 10);
    }
}
