//! suikou の CLI。
//!
//! 局所規則と文書指標の両方を自前で実装し、一つのレポートにまとめる。textlint は
//! 起動しない。外部のプロセスを起動するのは、`review` が git から基準の版を取る場合と、
//! `update` が同梱の `install.sh` を実行する場合だけである。
//!
//! 同じ局所規則を textlint のプリセットとしても実装し、`packages/` に置いている。
//! textlint を使う現場で同じ判定を受けられるようにするためである。両者の検出
//! 件数が一致することはゴールデンテストで保つ。
//!
//! 文書指標を textlint の中に収めない理由は、収めると解析基盤が JS に縛られ、
//! 検証済みの指標を実装の都合で捨てることになるためである。

mod baseline;
mod brief;
mod check;
mod doctype;
mod hook;
#[macro_use]
mod locale;
mod mcp;
mod morphology;
mod plot;
mod review;
mod setup;
mod terms;
mod update;

use anyhow::Result;
use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};

// 辞書の有無は `--version` で判別できるようにする。
// どちらのビルドを掴んでいるか分からないと、日本語が解析されない理由が読めない。
#[cfg(feature = "lindera-unidic")]
const LONG_VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), "\ndictionary: UniDic bundled");
#[cfg(feature = "lindera-unidic")]
const LONG_VERSION_JA: &str = concat!(env!("CARGO_PKG_VERSION"), "\n辞書: UniDic 同梱");
#[cfg(not(feature = "lindera-unidic"))]
const LONG_VERSION: &str = concat!(
    env!("CARGO_PKG_VERSION"),
    "\ndictionary: none. Japanese cannot be analyzed"
);
#[cfg(not(feature = "lindera-unidic"))]
const LONG_VERSION_JA: &str = concat!(
    env!("CARGO_PKG_VERSION"),
    "\n辞書: なし。日本語は解析できない"
);

#[derive(Parser)]
#[command(
    name = "suikou",
    version,
    long_version = LONG_VERSION,
    about = "Linter and authoring harness for technical documents"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Print the writing brief to put into a prompt before generation
    Brief {
        #[arg(long, default_value = "oss")]
        profile: String,
        #[arg(long, default_value = "auto")]
        lang: String,
        /// Level of detail: concise, balanced or detailed
        #[arg(long, default_value = "balanced")]
        detail: String,
        /// Document type. When given, the section outline and writing guidance come first
        #[arg(long)]
        doctype: Option<String>,
    },
    /// Check documents and print one report of local findings and document metrics
    Check {
        paths: Vec<String>,
        #[arg(long, default_value = "md")]
        format: String,
        #[arg(long, default_value = "auto")]
        lang: String,
        #[arg(long, default_value = "oss")]
        profile: String,
        /// Maximum size of the report. Findings are cut in order of severity
        #[arg(long)]
        budget: Option<usize>,
        /// Print nothing and return only the exit code
        #[arg(long)]
        quiet: bool,
        /// Lowest severity that makes the exit code non-zero: error or warning
        #[arg(long, default_value = "error")]
        fail_on: String,
    },
    /// Calibrate thresholds from a corpus and generate a profile
    Baseline {
        paths: Vec<String>,
        #[arg(long, default_value = "auto")]
        lang: String,
        /// Name of the generated profile
        #[arg(long, default_value = "custom")]
        name: String,
        /// Output file. Defaults to standard output
        #[arg(long)]
        out: Option<String>,
    },
    /// Extract established domain terms from documents into a vocabulary that the metaphor check skips
    Terms {
        paths: Vec<String>,
        #[arg(long, default_value = ".suikou/terms.toml")]
        out: String,
        #[arg(long, default_value = "auto")]
        lang: String,
        /// Minimum number of occurrences for a word to count as a domain term
        #[arg(long, default_value_t = suikou_core::terms::DEFAULT_MIN_COUNT)]
        min_count: usize,
    },
    /// Run as an MCP server
    Mcp,
    /// Respond as a hook. post-tool-use reads the hook JSON from standard input; config prints the JSON to add to `.claude/settings.json`
    Hook {
        /// post-tool-use or config
        event: String,
    },
    /// Install the skills, the agent and the hook for Claude Code. Defaults to `.claude` in the home directory
    Setup {
        /// Install into `.claude` in the working directory instead of the home directory
        #[arg(long)]
        project: bool,
    },
    /// Serve built documents and record review comments resolved to source positions
    Review {
        /// Directory of the built site
        built: Option<String>,
        /// Directory of the Markdown sources
        #[arg(long, default_value = "docs/content")]
        content: String,
        #[arg(long, default_value_t = 1414)]
        port: u16,
        /// URL prefix used at build time. Detected from the built site by default
        #[arg(long)]
        base_path: Option<String>,
        /// Do not serve; list the recorded comments with their source positions
        #[arg(long)]
        list: bool,
        /// Show sentences changed since this revision in red. Defaults to uncommitted changes
        #[arg(long, default_value = "HEAD")]
        since: String,
    },
    /// Explain why there is no daemon mode
    Daemon,
    /// Print the questions for choosing a document type, and the list of document types
    Doctype {
        #[arg(long, default_value = "ja")]
        lang: String,
        /// Print only the list of document types
        #[arg(long)]
        list: bool,
    },
    /// Create an outline to decide the structure before writing
    Plot {
        path: String,
        /// Document type. `suikou doctype --list` prints the list
        #[arg(long, default_value = "design")]
        doctype: String,
        #[arg(long, default_value = "ja")]
        lang: String,
        /// Recreate an existing outline
        #[arg(long)]
        force: bool,
    },
    /// Verify that the installed binary works as expected
    Selftest,
    /// Replace the running `suikou` when a newer release exists
    Update {
        /// Tag of the release to install. Also used to return to an older release
        #[arg(long)]
        version: Option<String>,
    },
}

struct SubcommandHelp {
    name: &'static str,
    about: &'static str,
    arguments: &'static [(&'static str, &'static str)],
}

const JAPANESE_HELP: &[SubcommandHelp] = &[
    SubcommandHelp {
        name: "brief",
        about: "生成前にプロンプトへ入れる制約ブロックを出力する",
        arguments: &[
            ("detail", "指示の詳細度。構造の規則は concise で守られるが、時点依存語は detailed が要る"),
            ("doctype", "ドキュメントタイプ。与えると、節の型枠と書き方の指針を先に出す"),
        ],
    },
    SubcommandHelp {
        name: "check",
        about: "局所指摘と文書指標の統合レポートを出力する",
        arguments: &[
            ("budget", "レポートの上限。severity の順に切り詰める"),
            ("quiet", "exit code だけを返す"),
            ("fail_on", "失敗の終了コードを返す重大度の下限。error か warning"),
        ],
    },
    SubcommandHelp {
        name: "baseline",
        about: "コーパスから閾値を較正しプロファイルを生成する",
        arguments: &[
            ("name", "生成するプロファイルの名前"),
            ("out", "出力先。省略時は標準出力に出す"),
        ],
    },
    SubcommandHelp {
        name: "terms",
        about: "文書群から分野で確立した語を取り出し、たとえの判定から除く語彙集を作る",
        arguments: &[
            ("min_count", "出現回数の下限。1回しか出ない語は分野の語と偶然の言い回しを見分けられない"),
        ],
    },
    SubcommandHelp {
        name: "mcp",
        about: "MCP サーバとして起動する",
        arguments: &[
        ],
    },
    SubcommandHelp {
        name: "hook",
        about: "hook として応答する。post-tool-use は標準入力から hook の JSON を読む。config は `.claude/settings.json` へ追記する JSON を出す",
        arguments: &[
            ("event", "post-tool-use または config"),
        ],
    },
    SubcommandHelp {
        name: "setup",
        about: "Claude Code へスキルとエージェントと hook を配置する。デフォルトはホームディレクトリの `.claude`",
        arguments: &[
            ("project", "ホームディレクトリではなく、作業ディレクトリの `.claude` へ配置する"),
        ],
    },
    SubcommandHelp {
        name: "review",
        about: "ビルド済みの文書を配信し、置かれたコメントを原文の位置へ解決して記録する",
        arguments: &[
            ("built", "ビルド成果物のディレクトリ"),
            ("content", "原文の Markdown が置かれたディレクトリ"),
            ("base_path", "ビルド時に与えた URL の接頭辞。デフォルトでは成果物から検出する"),
            ("list", "配信せず、記録済みのコメントを原文の位置つきで出す"),
            ("since", "この版から変わった文を赤字にする。デフォルトではコミットしていない変更を赤字にする"),
        ],
    },
    SubcommandHelp {
        name: "daemon",
        about: "常駐モードについて、置かないと決めた理由を出す",
        arguments: &[
        ],
    },
    SubcommandHelp {
        name: "doctype",
        about: "ドキュメントタイプを選ぶための問いと、ドキュメントタイプの一覧を出す",
        arguments: &[
            ("list", "問いを出さず、ドキュメントタイプの一覧だけを出す"),
        ],
    },
    SubcommandHelp {
        name: "plot",
        about: "書く前に構成を決めるための型枠を出す",
        arguments: &[
            ("doctype", "ドキュメントタイプ。一覧は `suikou doctype --list` で出る"),
            ("force", "既にあるプロットを作り直す"),
        ],
    },
    SubcommandHelp {
        name: "selftest",
        about: "インストールされたバイナリが期待どおりかを確かめる",
        arguments: &[
        ],
    },
    SubcommandHelp {
        name: "update",
        about: "新しいリリースがあれば、実行中の `suikou` を置き換える",
        arguments: &[
            ("version", "導入するリリースのタグ。古いリリースへ戻す場合にも使う"),
        ],
    },
];

fn command_in_message_language() -> clap::Command {
    let command = Cli::command();
    if locale::message_language() == locale::MessageLanguage::English {
        return command;
    }
    JAPANESE_HELP.iter().fold(
        command
            .about("技術文書のlintとハーネス")
            .long_version(LONG_VERSION_JA),
        |command, help| {
            command.mut_subcommand(help.name, |subcommand| {
                help.arguments.iter().fold(
                    subcommand.about(help.about),
                    |subcommand, (argument, text)| {
                        subcommand.mut_arg(argument, |arg| arg.help(*text))
                    },
                )
            })
        },
    )
}

/// 配布物の自己診断。
///
/// 辞書の有無を `#[cfg]` で表示するだけでは足りない。
/// 到達経路のない辞書はリンカに落とされるため、cfg は真でも実体がない場合がある。
/// 実際に読み込んで解析させ、動くことを確かめる。
fn selftest() -> Result<()> {
    use suikou_core::Lang;

    println!(
        "{}",
        crate::tr!("版: {}", "version: {}", env!("CARGO_PKG_VERSION"))
    );

    // 英語の経路は形態素解析器を必要としない。
    morphology::load(Lang::En)?;
    println!(
        "{}",
        crate::tr!("英語: 解析できる", "English: can be analyzed")
    );

    if morphology::HAS_DICTIONARY {
        let morph = morphology::load(Lang::Ja)?;
        let n = morph.tokenize("設定を変更し、確認する。").len();
        println!(
            "{}",
            crate::tr!(
                "日本語: 解析できる。辞書: UniDic 同梱（{n} トークン）",
                "Japanese: can be analyzed. Dictionary: UniDic bundled ({n} tokens)"
            )
        );
    } else {
        println!(
            "{}",
            crate::tr!(
                "日本語: 解析できない。辞書: なし",
                "Japanese: cannot be analyzed. Dictionary: none"
            )
        );
    }
    Ok(())
}

fn main() -> Result<()> {
    let cli = Cli::from_arg_matches(&command_in_message_language().get_matches())?;
    match cli.command {
        Command::Doctype { lang, list } => doctype::run(doctype::Options { lang, list }),
        Command::Plot {
            path,
            doctype,
            lang,
            force,
        } => plot::run(plot::Options {
            path,
            doctype,
            lang,
            force,
        }),
        Command::Selftest => selftest(),
        Command::Update { version } => update::run(version),
        Command::Brief {
            profile,
            lang,
            detail,
            doctype,
        } => {
            let text = brief::run(brief::Options {
                profile,
                lang,
                detail,
                doctype,
            })?;
            print!("{text}");
            Ok(())
        }
        Command::Check {
            paths,
            format,
            lang,
            profile,
            budget,
            quiet,
            fail_on,
        } => {
            let code = check::run(check::Options {
                paths,
                format: check::Format::parse(&format)?,
                lang,
                profile,
                budget,
                quiet,
                fail_on: check::FailOn::parse(&fail_on)?,
            })?;
            std::process::exit(code);
        }
        Command::Baseline {
            paths,
            lang,
            name,
            out,
        } => baseline::run(baseline::Options {
            paths,
            lang,
            name,
            out,
        }),
        Command::Terms {
            paths,
            out,
            lang,
            min_count,
        } => terms::run(terms::Options {
            paths,
            out,
            lang,
            min_count,
        }),
        Command::Mcp => mcp::run(),
        Command::Hook { event } => hook::run(&event),
        Command::Setup { project } => setup::run(project),
        Command::Review {
            built,
            content,
            port,
            base_path,
            list,
            since,
        } => review::run(review::Options {
            built: built.unwrap_or_else(|| "docs/site".into()).into(),
            content: content.into(),
            port,
            base_path,
            list,
            since,
        }),
        Command::Daemon => {
            // 辞書の読み込み（0.7 ミリ秒）に続いてプロセス起動そのものの
            // 費用を測った。release ビルドで `check` が数ミリ秒、`--version` が
            // 1 ミリ秒台であり、hooks から Write や Edit のたびに起動する使い方でも
            // 頭打ちにならない。常駐の形を置く根拠がないため実装しない。
            // 測った値と判断の経緯は decisions.md の D-25 にある。
            println!(
                "{}",
                tr!(
                    "daemon は用意しない。release ビルドでの起動は check で数ミリ秒、\n\
                     --version で1ミリ秒台に収まり、辞書の読み込みを合わせても\n\
                     hooks から都度起動する使い方で頭打ちにならないと測ってある。\n\
                     測った値と判断は docs/content/ja/decisions.md の D-25 にある。",
                    "There is no daemon. A release build starts in a few milliseconds for check\n\
                     and in about one millisecond for --version. Including the dictionary load,\n\
                     start-up was measured not to limit a hook that runs suikou on every write.\n\
                     The measurements and the decision are in D-25 of docs/content/en/decisions.md."
                )
            );
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_subcommand_and_documented_argument_has_japanese_help() {
        for subcommand in Cli::command().get_subcommands() {
            let japanese = JAPANESE_HELP
                .iter()
                .find(|help| help.name == subcommand.get_name())
                .unwrap_or_else(|| panic!("{} has no Japanese help", subcommand.get_name()));
            for argument in subcommand
                .get_arguments()
                .filter(|a| a.get_help().is_some())
            {
                let id = argument.get_id().as_str();
                assert!(
                    japanese.arguments.iter().any(|(name, _)| *name == id),
                    "{} {id} has no Japanese help",
                    subcommand.get_name()
                );
            }
        }
    }
}
