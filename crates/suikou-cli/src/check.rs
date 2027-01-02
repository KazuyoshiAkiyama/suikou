//! `suikou check` の実装。
//!
//! 一度の実行で全ての層の指摘を出す。層ごとに lint と修正を往復させないための構成である。
//! 文書指標は位置を持たないため方針として、局所指摘は位置つきで出す。

use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};
use suikou_core::check::evaluate_with_glossary;
use suikou_core::lang::{detect_lang, Lang};
use suikou_core::markdown::Document;
use suikou_core::profile::Profile;
use suikou_core::report::{Report, Severity};

use crate::morphology;

#[derive(serde::Deserialize, Default)]
struct AllowFile {
    #[serde(default)]
    words: Vec<String>,
}

fn read_words_exempt_from_style_rules() -> std::collections::HashSet<String> {
    let mut out = std::collections::HashSet::new();
    if let Ok(src) = std::fs::read_to_string(".suikou/terms.toml") {
        if let Ok(t) = toml::from_str::<suikou_core::terms::Terms>(&src) {
            out.extend(t.terms.into_iter().map(|x| x.word));
        }
    }
    if let Ok(src) = std::fs::read_to_string(".suikou/register-allow.toml") {
        if let Ok(a) = toml::from_str::<AllowFile>(&src) {
            out.extend(a.words);
        }
    }
    out
}

/// 作業ディレクトリの `.suikou/` にある設定。
#[derive(Default)]
pub(crate) struct Env {
    words_exempt_from_style_rules: std::collections::HashSet<String>,
    structure: StructureCfg,
    profile_override: Option<suikou_core::profile::ProfileOverride>,
}

impl Env {
    pub(crate) fn load() -> Result<Self> {
        Ok(Self {
            words_exempt_from_style_rules: read_words_exempt_from_style_rules(),
            structure: read_structure_cfg(),
            profile_override: read_override()?,
        })
    }
}

/// `.suikou/structure.toml` の中身。
///
/// パスの表と、ほかの道具が付けた宣言の読み替えを持つ。
#[derive(serde::Deserialize, Default)]
struct StructureCfg {
    #[serde(default)]
    paths: std::collections::HashMap<String, String>,
    #[serde(default)]
    front_matter: FrontMatterCfg,
}

/// フロントマターの別の欄を型の宣言として読む設定。
///
/// Hugo の `content_type` のように、型を既に宣言している文書がある。
/// その場合に `doctype:` を書き足させると、文書を触らずに済む道を閉ざす。
#[derive(serde::Deserialize, Default)]
struct FrontMatterCfg {
    #[serde(default)]
    field: String,
    #[serde(default)]
    map: std::collections::HashMap<String, String>,
}

fn read_structure_cfg() -> StructureCfg {
    std::fs::read_to_string(".suikou/structure.toml")
        .ok()
        .and_then(|s| toml::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn front_matter(src: &str) -> Option<&str> {
    src.strip_prefix("---\n")
        .or_else(|| src.strip_prefix("---\r\n"))
        .and_then(|r| r.split_once("\n---"))
        .map(|x| x.0)
}

pub fn field_value<'a>(fm: &'a str, field: &str) -> Option<&'a str> {
    fm.lines().find_map(|l| {
        l.strip_prefix(field)?
            .strip_prefix(':')
            .map(|v| v.trim().trim_matches('"'))
    })
}

pub(crate) fn resolve_doctype(env: &Env, src: &str, path: Option<&Path>) -> Option<String> {
    declared_doctype(&env.structure, src, path).or_else(|| path.and_then(crate::plot::plot_doctype))
}

fn declared_doctype(cfg: &StructureCfg, src: &str, path: Option<&Path>) -> Option<String> {
    if let Some(fm) = front_matter(src) {
        if let Some(v) = field_value(fm, "doctype").filter(|v| !v.is_empty()) {
            return Some(v.to_string());
        }
        if !cfg.front_matter.field.is_empty() {
            if let Some(v) = field_value(fm, &cfg.front_matter.field) {
                if let Some(name) = cfg.front_matter.map.get(v) {
                    return Some(name.clone());
                }
            }
        }
    }
    path.and_then(|p| doctype_from_paths(cfg, p))
}

fn relative_to_working_directory(path: &Path) -> &Path {
    let working_directory = std::env::current_dir().unwrap_or_default();
    let without_leading_dot = path.strip_prefix(".").unwrap_or(path);
    without_leading_dot
        .strip_prefix(&working_directory)
        .unwrap_or(without_leading_dot)
}

fn doctype_from_paths(cfg: &StructureCfg, path: &Path) -> Option<String> {
    let path = relative_to_working_directory(path);
    cfg.paths
        .iter()
        .filter(|(file_or_directory, _)| path.starts_with(file_or_directory))
        .max_by_key(|(file_or_directory, _)| file_or_directory.len())
        .map(|(_, doctype)| doctype.clone())
}

pub(crate) fn analyze(
    src: &str,
    lang_spec: &str,
    profile: &Profile,
    path: Option<&Path>,
    env: &Env,
) -> Result<(Lang, Report)> {
    let doc = Document::parse(src);
    let lang = resolve_lang(lang_spec, src)?;

    let declared = resolve_doctype(env, src, path);
    let dt = match &declared {
        Some(name) => Some(crate::doctype::lookup(name).map_err(|e| match path {
            Some(p) => anyhow::anyhow!("{}: {e}", p.display()),
            None => e,
        })?),
        None => None,
    };
    let (tuned, silenced) = match &declared {
        Some(name) => profile.for_doctype(name, env.profile_override.as_ref()),
        None => (profile.clone(), Vec::new()),
    };

    let mut report = morphology::with_loaded_once_per_thread(lang, |morph| {
        evaluate_with_glossary(
            &doc,
            lang,
            morph,
            &tuned,
            &env.words_exempt_from_style_rules,
        )
    })?;
    report
        .local
        .extend(suikou_core::structure::check_universal(&doc, lang));
    report
        .local
        .extend(suikou_core::structure::check_lead(&doc, lang));
    if let Some(dt) = dt {
        report
            .local
            .extend(suikou_core::structure::check_doctype(&doc, lang, dt));
        report
            .local
            .extend(suikou_core::structure::check_work_notes(&doc, lang, dt));
    }
    if let Some(heads) = path.and_then(crate::plot::plot_headings) {
        report
            .local
            .extend(suikou_core::structure::check_plot(&doc, &heads));
    }
    let headings_may_be_numbered =
        silenced.contains(&suikou_core::rules::RULE_NUMBERED_HEADING.to_string());
    report.local.retain(|f| {
        let checks_section_numbers = f.rule_id
            == suikou_core::section_numbers::RULE_SECTION_NUMBER_ORDER
            || f.rule_id == suikou_core::section_numbers::RULE_SECTION_REFERENCE;
        !silenced.contains(&f.rule_id) && (headings_may_be_numbered || !checks_section_numbers)
    });
    if crate::locale::message_language() == crate::locale::MessageLanguage::English {
        report = report.into_english();
    }
    Ok((lang, report))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Md,
    Json,
    Text,
}

impl Format {
    pub fn parse(name: &str) -> Result<Self> {
        match name {
            "md" => Ok(Self::Md),
            "json" => Ok(Self::Json),
            "text" => Ok(Self::Text),
            other => bail!(
                "{}",
                crate::tr!(
                    "--format は md、json、text のいずれかとする。与えられた値は {other}",
                    "--format must be md, json or text. Got {other}"
                )
            ),
        }
    }
}

pub struct Options {
    pub paths: Vec<String>,
    pub format: Format,
    pub lang: String,
    pub profile: String,
    pub budget: Option<usize>,
    pub quiet: bool,
    pub fail_on: FailOn,
}

/// 失敗を返す重大度の下限。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailOn {
    /// error があるときだけ失敗を返す。既定である。
    Error,
    /// warning か error があるときに失敗を返す。CI と、検査の合格を確かめる hooks で使う。
    Warning,
}

impl FailOn {
    pub fn parse(name: &str) -> Result<Self> {
        match name {
            "error" => Ok(Self::Error),
            "warning" => Ok(Self::Warning),
            other => bail!(
                "{}",
                crate::tr!(
                    "--fail-on は error か warning とする。与えられた値は {other}",
                    "--fail-on must be error or warning. Got {other}"
                )
            ),
        }
    }
}

/// 最も重い重大度から終了コードを決める。info では失敗を返さない。
pub fn exit_code(worst: Option<Severity>, fail_on: FailOn) -> i32 {
    match (worst, fail_on) {
        (Some(Severity::Error), _) => EXIT_ERROR,
        (Some(Severity::Warning), FailOn::Warning) => EXIT_ERROR,
        _ => EXIT_OK,
    }
}

/// 終了コード。hooks から差し戻すかどうかの判断に使う。
pub const EXIT_OK: i32 = 0;
pub const EXIT_ERROR: i32 = 1;

// brief からも使うため crate 内に公開する。プロファイルの読み込み方を
// 二重に書かないための共有である。
pub(crate) fn load_profile(name: &str) -> Result<Profile> {
    let mut profile = match Profile::builtin(name) {
        Some(p) => p,
        None => {
            let path = Path::new(name);
            if !path.exists() {
                bail!(
                    "{}",
                    crate::tr!(
                        "プロファイル {name} が見つからない。組み込みは oss と service",
                        "profile {name} not found. The built-in profiles are oss and service"
                    )
                );
            }
            let src = std::fs::read_to_string(path)
                .with_context(|| crate::tr!("{name} を読めない", "cannot read {name}"))?;
            toml::from_str(&src)
                .with_context(|| crate::tr!("{name} を解釈できない", "cannot parse {name}"))?
        }
    };
    apply_override(&mut profile)?;
    Ok(profile)
}

/// `.suikou/profile.toml` があれば重ねる。
///
/// プロファイルごと差し替えると、変えたい1つの値のために全部を写すことになる。
/// 漢語率と漢字率は分野で幅が大きく、どこを警告とするかは文書の性質で変わる。
/// その判断をプロジェクトに渡すために、変えたい閾値だけを書けるようにする。
const OVERRIDE_PATH: &str = ".suikou/profile.toml";

/// `.suikou/profile.toml` を読む。無い場合は上書き無しとする。
fn read_override() -> Result<Option<suikou_core::profile::ProfileOverride>> {
    let Ok(src) = std::fs::read_to_string(OVERRIDE_PATH) else {
        return Ok(None);
    };
    let ov = toml::from_str(&src).with_context(|| {
        crate::tr!(
            "{OVERRIDE_PATH} を解釈できない",
            "cannot parse {OVERRIDE_PATH}"
        )
    })?;
    Ok(Some(ov))
}

fn apply_override(profile: &mut Profile) -> Result<()> {
    let Some(ov) = read_override()? else {
        return Ok(());
    };
    profile
        .apply(&ov)
        .map_err(|e| anyhow::anyhow!("{OVERRIDE_PATH}: {e}"))?;
    Ok(())
}

// `baseline` と `terms` も同じ集め方と言語判定を要るため、crate 内に公開する。
// 重複させると、パスの集め方がサブコマンドごとに黙って食い違う経路ができる。
pub(crate) fn resolve_lang(spec: &str, text: &str) -> Result<Lang> {
    match spec {
        "auto" => Ok(detect_lang(text)),
        "ja" => Ok(Lang::Ja),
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

pub(crate) fn collect(paths: &[String]) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for p in paths {
        let path = PathBuf::from(p);
        if path.is_dir() {
            collect_dir(&path, &mut out)?;
        } else {
            out.push(path);
        }
    }
    if out.is_empty() {
        bail!(
            "{}",
            crate::tr!("対象のファイルがない", "no files to check")
        );
    }
    out.sort();
    Ok(out)
}

fn collect_dir(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    for entry in std::fs::read_dir(dir)
        .with_context(|| crate::tr!("{} を読めない", "cannot read {}", dir.display()))?
    {
        let path = entry?.path();
        if path.is_dir() {
            collect_dir(&path, out)?;
        } else if path.extension().is_some_and(|e| e == "md") {
            out.push(path);
        }
    }
    Ok(())
}

fn text_format(path: &Path, report: &Report) -> String {
    let mut out = String::new();
    for m in &report.document {
        out.push_str(&format!(
            "{}: {} {}\n",
            path.display(),
            m.metric,
            m.guidance
        ));
    }
    for f in &report.local {
        for p in &f.positions {
            out.push_str(&format!(
                "{}:{}:{}: {} [{}]\n",
                path.display(),
                p.line,
                p.column,
                f.message,
                f.rule_id
            ));
        }
    }
    out
}

struct Checked {
    worst: Option<Severity>,
    output: Output,
}

enum Output {
    Quiet,
    Json(serde_json::Value),
    Rendered(String),
}

fn check_file(
    path: &Path,
    opts: &Options,
    profile: &Profile,
    env: &Env,
    budget_per_file: Option<usize>,
    heading_per_file: bool,
) -> Result<Checked> {
    let src = std::fs::read_to_string(path)
        .with_context(|| crate::tr!("{} を読めない", "cannot read {}", path.display()))?;
    let (_lang, mut report) = analyze(&src, &opts.lang, profile, Some(path), env)?;
    if let Some(budget) = budget_per_file {
        report.trim_to(budget);
    }
    let output = match opts.format {
        _ if opts.quiet => Output::Quiet,
        Format::Json => Output::Json(
            serde_json::to_value(&report)
                .context(crate::tr!("JSON にできない", "cannot serialize to JSON"))?,
        ),
        Format::Text => Output::Rendered(text_format(path, &report)),
        Format::Md => {
            let body = report.to_markdown();
            if heading_per_file && !body.is_empty() {
                Output::Rendered(format!("# {}\n\n{body}", path.display()))
            } else {
                Output::Rendered(body)
            }
        }
    };
    Ok(Checked {
        worst: report.worst_severity(),
        output,
    })
}

fn in_parallel_keeping_order<T: Send>(
    files: &[PathBuf],
    check: impl Fn(&Path) -> T + Sync,
) -> Vec<T> {
    let workers = std::thread::available_parallelism()
        .map_or(1, |n| n.get())
        .min(files.len());
    if workers <= 1 {
        return files.iter().map(|path| check(path)).collect();
    }
    let next_file = std::sync::atomic::AtomicUsize::new(0);
    let mut results: Vec<Option<T>> = files.iter().map(|_| None).collect();
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                scope.spawn(|| {
                    let mut checked = Vec::new();
                    loop {
                        let i = next_file.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(path) = files.get(i) else {
                            return checked;
                        };
                        checked.push((i, check(path)));
                    }
                })
            })
            .collect();
        for handle in handles {
            for (i, result) in handle.join().expect("検査のスレッドが異常終了した") {
                results[i] = Some(result);
            }
        }
    });
    results
        .into_iter()
        .map(|result| result.expect("すべてのファイルを検査した"))
        .collect()
}

pub fn run(opts: Options) -> Result<i32> {
    let profile = load_profile(&opts.profile)?;
    let env = Env::load()?;
    let files = collect(&opts.paths)?;
    let budget_per_file = opts.budget.map(|budget| budget / files.len());
    let heading_per_file = files.len() > 1;

    let checked = in_parallel_keeping_order(&files, |path| {
        check_file(
            path,
            &opts,
            &profile,
            &env,
            budget_per_file,
            heading_per_file,
        )
    });

    let mut worst: Option<Severity> = None;
    let mut json = serde_json::Map::new();
    let mut rendered = String::new();
    for (path, checked) in files.iter().zip(checked) {
        let checked = checked?;
        worst = Severity::most_severe(worst.into_iter().chain(checked.worst));
        match checked.output {
            Output::Quiet => {}
            Output::Json(report) => {
                json.insert(path.display().to_string(), report);
            }
            Output::Rendered(text) => rendered.push_str(&text),
        }
    }

    if !opts.quiet {
        if opts.format == Format::Json {
            println!("{}", serde_json::to_string_pretty(&json)?);
        } else {
            print!("{rendered}");
        }
    }

    Ok(exit_code(worst, opts.fail_on))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(src: &str) -> StructureCfg {
        toml::from_str(src).unwrap()
    }

    #[test]
    fn results_of_parallel_checks_keep_the_order_of_the_files() {
        let files: Vec<PathBuf> = (0..200).map(|i| PathBuf::from(i.to_string())).collect();
        let names = in_parallel_keeping_order(&files, |path| path.display().to_string());
        let expected: Vec<String> = (0..200).map(|i| i.to_string()).collect();
        assert_eq!(names, expected);
    }

    #[test]
    fn a_path_entry_matches_whole_directory_names_only() {
        let c = cfg("[paths]\n\"docs/ja\" = \"howto\"\n\"README.md\" = \"readme\"\n");
        assert_eq!(
            doctype_from_paths(&c, Path::new("docs/ja/x.md")).as_deref(),
            Some("howto")
        );
        assert_eq!(
            doctype_from_paths(&c, Path::new("./docs/ja/x.md")).as_deref(),
            Some("howto")
        );
        assert_eq!(
            doctype_from_paths(&c, Path::new("docs/japanese/x.md")),
            None
        );
        assert_eq!(doctype_from_paths(&c, Path::new("README.md.bak")), None);
        let absolute = std::env::current_dir().unwrap().join("docs/ja/x.md");
        assert_eq!(doctype_from_paths(&c, &absolute).as_deref(), Some("howto"));
    }

    #[test]
    fn an_empty_doctype_field_declares_nothing() {
        let src = "---\ndoctype:\n---\n# T\n";
        assert_eq!(declared_doctype(&StructureCfg::default(), src, None), None);
    }

    #[test]
    fn front_matter_with_crlf_line_endings_declares_the_doctype() {
        let src = "---\r\ndoctype: howto\r\n---\r\n# T\r\n";
        assert_eq!(
            field_value(front_matter(src).unwrap(), "doctype"),
            Some("howto")
        );
    }

    #[test]
    fn text_without_a_path_still_declares_its_doctype() {
        let profile = Profile::builtin("oss").unwrap();
        let src = "---\ndoctype: nope\n---\n# T\n\nBody text.\n";
        let err = analyze(src, "en", &profile, None, &Env::default()).expect_err("知らないタイプ");
        assert!(err.to_string().contains("nope"), "{err}");
    }

    #[test]
    fn the_format_is_read_from_its_name() {
        assert_eq!(Format::parse("md").unwrap(), Format::Md);
        assert_eq!(Format::parse("json").unwrap(), Format::Json);
        assert_eq!(Format::parse("text").unwrap(), Format::Text);
        assert!(Format::parse("xml").is_err());
    }

    // 既定では error があるときだけ失敗を返す。`--fail-on warning` は warning でも失敗を返す。
    #[test]
    fn the_exit_code_follows_the_fail_on_level() {
        assert_eq!(exit_code(None, FailOn::Error), EXIT_OK);
        assert_eq!(exit_code(Some(Severity::Info), FailOn::Warning), EXIT_OK);
        assert_eq!(exit_code(Some(Severity::Warning), FailOn::Error), EXIT_OK);
        assert_eq!(
            exit_code(Some(Severity::Warning), FailOn::Warning),
            EXIT_ERROR
        );
        assert_eq!(exit_code(Some(Severity::Error), FailOn::Error), EXIT_ERROR);
        assert_eq!(
            exit_code(Some(Severity::Error), FailOn::Warning),
            EXIT_ERROR
        );
    }

    #[test]
    fn the_fail_on_level_is_read_from_its_name() {
        assert_eq!(FailOn::parse("error").unwrap(), FailOn::Error);
        assert_eq!(FailOn::parse("warning").unwrap(), FailOn::Warning);
        assert!(FailOn::parse("info").is_err());
    }

    #[test]
    fn the_front_matter_doctype_wins() {
        let c = cfg("[paths]\n\"docs/\" = \"reference\"\n");
        let src = "---\ntitle: \"x\"\ndoctype: \"design\"\n---\n\n本文。\n";
        let got = declared_doctype(&c, src, Some(Path::new("docs/x.md")));
        assert_eq!(got.as_deref(), Some("design"));
    }

    #[test]
    fn the_path_table_applies_when_the_front_matter_is_silent() {
        let c = cfg("[paths]\n\"docs/\" = \"reference\"\n\"docs/how/\" = \"howto\"\n");
        // 長い接頭辞が勝つ。
        let got = declared_doctype(&c, "本文。\n", Some(Path::new("docs/how/x.md")));
        assert_eq!(got.as_deref(), Some("howto"));
    }

    // ほかの道具が付けた宣言を読み替える。文書を書き換えずに型を当てられる。
    #[test]
    fn a_foreign_front_matter_field_is_mapped() {
        let c = cfg("[front_matter]\nfield = \"content_type\"\n\n\
             [front_matter.map]\ntask = \"howto\"\n");
        let src = "---\ntitle: \"x\"\ncontent_type: task\n---\n\nBody.\n";
        let got = declared_doctype(&c, src, Some(Path::new("x.md")));
        assert_eq!(got.as_deref(), Some("howto"));
    }

    // 表に無い値は型を決めない。こちらの見立てで割り当てないためである。
    #[test]
    fn an_unmapped_value_declares_nothing() {
        let c = cfg("[front_matter]\nfield = \"content_type\"\n\n\
             [front_matter.map]\ntask = \"howto\"\n");
        let src = "---\ncontent_type: feature_gate\n---\n\nBody.\n";
        assert_eq!(declared_doctype(&c, src, Some(Path::new("x.md"))), None);
    }

    #[test]
    fn our_own_field_beats_the_foreign_one() {
        let c = cfg("[front_matter]\nfield = \"content_type\"\n\n\
             [front_matter.map]\ntask = \"howto\"\n");
        let src = "---\ncontent_type: task\ndoctype: \"reference\"\n---\n\nBody.\n";
        let got = declared_doctype(&c, src, Some(Path::new("x.md")));
        assert_eq!(got.as_deref(), Some("reference"));
    }

    #[test]
    fn a_document_declaring_nothing_gets_no_doctype() {
        assert_eq!(
            declared_doctype(
                &StructureCfg::default(),
                "本文。\n",
                Some(Path::new("x.md"))
            ),
            None
        );
    }
}
