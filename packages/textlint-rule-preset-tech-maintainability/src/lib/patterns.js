"use strict";

// M1〜M7の正規表現と語彙。
//
// crates/suikou-core/src/rules/mod.rs の同名の定数・正規表現を一字一句写した
// ものである。CLAUDE.md が禁じているとおり、ここで語彙を思いつきで増減しては
// ならない。変えるときは Rust 側を先に変え、実測か明文のスタイルガイドの根拠を
// docs/content/*/decisions.md に書いてから、この対応表を追随させる。
//
// 全角数字は ０-９ (０-９) として埋め込んである。ソース中に全角文字を
// 直接書くと、エディタやフォントの都合で読み違えやすいための処置である。

const FULLWIDTH_DIGITS = "０-９";
const KANJI_DIGITS = "一二三四五六七八九十";

/** M6。厳格版に絞る。new / now / future / existing を含めると偽陽性が多い。 */
const TIME_DEPENDENT_JA = [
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
    // 書いた時点を起点にする語。Google の timeless documentation が
    // recently と soon と new を挙げており、その日本語側にあたる。
    "最近",
    "近年",
    "直近",
    "先日",
    "従来",
    "当面",
];

/**
 * M1。英語の導入文がこれらを含めば完全な導入とみなす。
 * 厳密には定形動詞の有無を見るべきだが、この判定だけで
 * AWS S3 ユーザーガイドと Linux kernel を分離できている。
 */
const EN_LEAD_IN_MARKERS = ["the following", "as follows", "these", "below", "steps", "following"];

const RE_M2_JA = new RegExp(
    `[0-9${FULLWIDTH_DIGITS}${KANJI_DIGITS}]+\\s*[つ個点種類]の\\s*` +
        "(?:理由|方法|ポイント|点|要素|ステップ|手順|方針|特徴|観点|側面|利点|欠点|課題|原則|要因|種類)" +
        `|(?:以下|次)の\\s*[0-9${FULLWIDTH_DIGITS}${KANJI_DIGITS}]+\\s*[つ個点]` +
        `|[0-9${FULLWIDTH_DIGITS}${KANJI_DIGITS}]+\\s*[つ個]あ(?:る|ります)`,
    "g",
);

const RE_M2_EN =
    /\b(two|three|four|five|six|seven|2|3|4|5|6|7)\s+(reasons|ways|steps|things|types|categories|benefits|points|factors|approaches|options|principles|rules|components|parts|key\s+\w+|main\s+\w+)\b/gi;

const RE_M3 = new RegExp(
    `^#{1,6}\\s*(?:第?\\s*[0-9${FULLWIDTH_DIGITS}]+\\s*[.．、)）章節]|[0-9${FULLWIDTH_DIGITS}]+\\s*[-–]\\s)`,
);

const RE_M4 = new RegExp(`^\\s*[-*+]\\s+[0-9${FULLWIDTH_DIGITS}]+\\s*[.)．）、]\\s`);

const RE_M6_EN =
    /\b(currently|presently|eventually|soon|as of this writing|at present|in the (?:near )?future|for now|recently|lately|these days|nowadays|so far|for the time being|up to now)\b/gi;

/**
 * 絶対の係留。これがある文では M6 を見送る。
 *
 * 時点に触れること自体は誤りではない。読む時点で意味が変わることが誤りである。
 * 西暦、バージョン番号、番号の付いた文書は、読む時点によらず同じ時点を指す。
 */
// 年と月を含む日付。文書の冒頭か末尾にあれば、時点に依存する語の基準になる。
// crates/suikou-core/src/rules/mod.rs の re_date と対になる。
const MONTH = "(?:Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)[a-z]*\\.?";
const DATE =
    "(?:(?:19|20)\\d{2}\\s*[-/年]\\s*\\d{1,2}" +
    `|\\b${MONTH}\\s+(?:\\d{1,2},?\\s+)?(?:19|20)\\d{2}` +
    `|\\b\\d{1,2}\\s+${MONTH}\\s+(?:19|20)\\d{2})`;
const RE_DATE = new RegExp(DATE);
// 本文のブロックでは、括弧の中の日付だけを文書の日付として扱う。
const RE_PARENTHESIZED_DATE = new RegExp(`[（(][^（）()]*${DATE}[^（）()]*[）)]`);

const RE_ANCHOR = /(19|20)\d{2}\s*(年|-|\/)|v\d+\.\d+|\d+\.\d+\.\d+|(RFC|KEP|ADR|D-)\s*\d+/;

/** 係留のない相対の期間。数を伴うため語の一覧では網羅できない。 */
const RE_RELATIVE_PERIOD_JA = new RegExp(
    `(直近|過去|ここ|この)\\s*[0-9${FULLWIDTH_DIGITS}${KANJI_DIGITS}]+\\s*(年|ヶ月|か月|箇月|週間|日間)` +
        "|(先|今|来)(週|月|年度|年)",
    "g",
);

const RE_RELATIVE_PERIOD_EN =
    /\b((in|over|for|during)\s+the\s+(past|last)\s+\w+\s+(years?|months?|weeks?|days?)|(last|next)\s+(week|month|quarter|year))\b/gi;

/** M6 の日本語。語の一覧は TIME_DEPENDENT_JA を正本とし、そこから組み立てる。 */
const RE_M6_JA = new RegExp(TIME_DEPENDENT_JA.join("|"), "g");

const RE_M7_JA = /(?:など|等)[。、）)]?\s*$/;
const RE_M7_EN = /(etc\.|and so on|and more)\s*[.)]?\s*$/i;

// M2 は数が前方参照しているときだけ当てる。
// crates/suikou-core/src/rules/mod.rs の m2_forward_reference() と同じ条件。
// 同じ文で列挙を済ませた文は、数を増やすならその文を書き換えることになり壊れない。
// 経緯は D-45 にある。
const RE_M2_FORWARD_JA = /以下|次の|次に|下記/;
const RE_M2_FORWARD_EN = /\b(following|below|these)\b/i;
// 地の文で列挙を続ける語。これが続く場合は前方参照とみなす。
const RE_M2_ENUM_JA = /^\s*(?:第[一二三四五六七八九1-9１-９]|まず|最初に|一つ目|二つ目|1つ目|2つ目|ひとつは|もう(?:ひと|一)つ)/;
const RE_M2_ENUM_EN = /^\s*(?:first|second|third|the first|one is|another is|to begin)/i;

module.exports = {
    RE_M2_FORWARD_JA,
    RE_M2_FORWARD_EN,
    RE_M2_ENUM_JA,
    RE_M2_ENUM_EN,
    TIME_DEPENDENT_JA,
    EN_LEAD_IN_MARKERS,
    RE_M2_JA,
    RE_M2_EN,
    RE_M3,
    RE_M4,
    RE_M6_EN,
    RE_ANCHOR,
    RE_DATE,
    RE_PARENTHESIZED_DATE,
    RE_RELATIVE_PERIOD_JA,
    RE_RELATIVE_PERIOD_EN,
    RE_M6_JA,
    RE_M7_JA,
    RE_M7_EN,
};
