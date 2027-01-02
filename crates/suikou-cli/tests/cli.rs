#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn empty_dir(test_name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("suikou-update-{}-{test_name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn install_unless_newer(release: &str, installed: &str, dir: &Path) -> Output {
    install_unless_newer_in_locale(release, installed, dir, "ja_JP.UTF-8")
}

fn install_unless_newer_in_locale(
    release: &str,
    installed: &str,
    dir: &Path,
    locale: &str,
) -> Output {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../install.sh");
    Command::new("sh")
        .arg(script)
        .env("SUIKOU_LANG", locale)
        .args([
            "--version",
            release,
            "--only-newer-than",
            installed,
            // The installer has no release for some CPUs on which the tests run.
            "--target",
            "x86_64-unknown-linux-gnu",
            "--dir",
        ])
        .arg(dir)
        .output()
        .unwrap()
}

#[test]
fn the_installer_installs_nothing_when_the_release_is_not_newer_than_the_installed_version() {
    for (release, installed) in [
        ("v0.7.0", "0.7.0"),
        ("v0.6.0", "0.7.0"),
        ("v0.9.0", "0.10.0"),
        ("v0.7.9", "0.8.0"),
    ] {
        let dir = empty_dir(&format!("{release}-{installed}"));
        let output = install_unless_newer(release, installed, &dir);
        assert!(output.status.success(), "{release} over {installed}");
        assert!(!dir.join("suikou").exists(), "{release} over {installed}");
    }
}

#[test]
fn update_refuses_extra_arguments_instead_of_passing_them_to_the_installer() {
    let output = Command::new(env!("CARGO_BIN_EXE_suikou"))
        .args(["update", "--dir", "/tmp"])
        .output()
        .unwrap();
    // 2 is the usage error of clap. A failing installer returns 1.
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn the_installer_follows_the_locale() {
    for (locale, japanese) in LOCALES {
        let dir = empty_dir(&format!("installer-{locale}"));
        let output = install_unless_newer_in_locale("v0.6.0", "0.7.0", &dir, locale);
        assert!(output.status.success(), "{locale}");
        assert_language(&output.stdout, japanese);
    }
}

#[test]
fn errors_follow_the_locale() {
    for (locale, japanese) in LOCALES {
        let output = Command::new(env!("CARGO_BIN_EXE_suikou"))
            .args(["check", "--format", "bogus", "README.md"])
            .env("SUIKOU_LANG", locale)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("--format"));
        assert_language(&output.stderr, japanese);
    }
}

fn help_in_locale(arguments: &[&str], locale: &str) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_suikou"))
        .args(arguments)
        .env("SUIKOU_LANG", locale)
        .output()
        .unwrap();
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn has_japanese(text: &str) -> bool {
    text.chars()
        .any(|c| ('ぁ'..='ん').contains(&c) || ('一'..='鿿').contains(&c))
}

const LOCALES: [(&str, bool); 2] = [("ja_JP.UTF-8", true), ("en_US.UTF-8", false)];

fn assert_language(output: &[u8], japanese: bool) {
    let text = String::from_utf8_lossy(output);
    assert!(!text.trim().is_empty());
    assert_eq!(has_japanese(&text), japanese, "{text}");
}

#[test]
fn help_is_english_outside_a_japanese_locale() {
    for arguments in [
        &["--help"][..],
        &["check", "--help"],
        &["review", "--help"],
        &["--version"],
    ] {
        let help = help_in_locale(arguments, "en_US.UTF-8");
        assert!(!help.is_empty(), "{arguments:?}");
        assert!(!has_japanese(&help), "{arguments:?}\n{help}");
    }
}

#[test]
fn help_is_japanese_in_a_japanese_locale() {
    assert!(has_japanese(&help_in_locale(&["--help"], "ja_JP.UTF-8")));
    for subcommand in ["check", "review"] {
        let help = help_in_locale(&[subcommand, "--help"], "ja_JP.UTF-8");
        let (about, options) = help.split_once("Options:").expect("no options");
        assert!(has_japanese(about), "{subcommand}\n{help}");
        assert!(has_japanese(options), "{subcommand}\n{help}");
    }
}

#[test]
fn the_report_follows_the_locale_and_not_the_language_of_the_document() {
    let document = empty_dir("report").join("document.md");
    std::fs::write(&document, "# Title\n\nThe tool currently reads one file.\n").unwrap();
    for (locale, japanese) in LOCALES {
        let output = Command::new(env!("CARGO_BIN_EXE_suikou"))
            .arg("check")
            .arg(&document)
            .args(["--lang", "en"])
            .env("SUIKOU_LANG", locale)
            .output()
            .unwrap();
        assert!(String::from_utf8_lossy(&output.stdout).contains("maint/time-dependent"));
        assert_language(&output.stdout, japanese);
    }
}

fn check_report(test_name: &str, source: &str) -> String {
    let document = empty_dir(test_name).join("document.md");
    std::fs::write(&document, source).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_suikou"))
        .arg("check")
        .arg(&document)
        .args(["--lang", "en"])
        .env("SUIKOU_LANG", "en_US.UTF-8")
        .output()
        .unwrap();
    String::from_utf8_lossy(&output.stdout).into_owned()
}

const BODY_WITH_A_SKIPPED_SECTION_NUMBER: &str =
    "# Title\n\nThe tool reads one file.\n\n## 1. Summary\n\nIt reads a file.\n\n## 3. Design\n\nIt writes a file.\n";

#[test]
fn a_design_document_gets_its_section_numbers_checked_instead_of_forbidden() {
    let report = check_report(
        "section-numbers-design",
        &format!("---\ndoctype: design\n---\n{BODY_WITH_A_SKIPPED_SECTION_NUMBER}"),
    );
    assert!(report.contains("maint/section-number-order"), "{report}");
    assert!(!report.contains("maint/numbered-heading"), "{report}");
}

#[test]
fn a_document_that_must_not_number_headings_gets_no_section_number_check() {
    let report = check_report("section-numbers-other", BODY_WITH_A_SKIPPED_SECTION_NUMBER);
    assert!(report.contains("maint/numbered-heading"), "{report}");
    assert!(!report.contains("maint/section-number-order"), "{report}");
}

#[test]
fn mcp_answers_a_broken_line_with_a_parse_error_and_keeps_serving() {
    use std::io::Write;
    let mut server = Command::new(env!("CARGO_BIN_EXE_suikou"))
        .arg("mcp")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    server
        .stdin
        .take()
        .unwrap()
        .write_all(b"not json\n{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n")
        .unwrap();
    let output = server.wait_with_output().unwrap();
    let replies: Vec<serde_json::Value> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(replies.len(), 2, "{replies:?}");
    assert_eq!(replies[0]["error"]["code"], -32700);
    assert!(replies[0]["id"].is_null());
    assert_eq!(replies[1]["id"], 1);
}

#[test]
fn check_reads_the_doctype_and_the_headings_back_from_the_plot() {
    use suikou_core::lang::Lang;
    for (spec, lang) in [("ja", Lang::Ja), ("en", Lang::En)] {
        let dir = empty_dir(&format!("plot-{spec}"));
        let suikou = |arguments: &[&str]| {
            let output = Command::new(env!("CARGO_BIN_EXE_suikou"))
                .current_dir(&dir)
                .args(arguments)
                .output()
                .unwrap();
            String::from_utf8_lossy(&output.stdout).into_owned()
        };
        let sections = &suikou_core::structure::doctypes()["design"].sections;
        let planned: String = sections
            .iter()
            .map(|s| format!("## {}\n\nThe tool reads one file.\n\n", s.names(lang)[0]))
            .collect();
        suikou(&["plot", "document.md", "--doctype", "design", "--lang", spec]);

        std::fs::write(dir.join("document.md"), format!("# Title\n\n{planned}")).unwrap();
        let report = suikou(&["check", "document.md", "--lang", "en"]);
        assert!(!report.contains("structure/plot-mismatch"), "{report}");

        std::fs::write(
            dir.join("document.md"),
            "# Title\n\n## Unplanned\n\nThe tool reads one file.\n",
        )
        .unwrap();
        let report = suikou(&["check", "document.md", "--lang", "en"]);
        assert!(report.contains("structure/plot-mismatch"), "{report}");
        assert!(report.contains("structure/missing-section"), "{report}");
    }
}

#[test]
fn a_name_defined_by_the_project_is_checked() {
    let project = empty_dir("defined-name");
    std::fs::create_dir(project.join(".suikou")).unwrap();
    std::fs::write(
        project.join(".suikou/defined.toml"),
        "[[defined]]\nname = \"plot\"\ninstead_of = [\"outline file\"]\n",
    )
    .unwrap();
    std::fs::write(
        project.join("document.md"),
        "# Title\n\nThe tool reads the outline file first.\n",
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_suikou"))
        .current_dir(&project)
        .args(["check", "document.md", "--lang", "en"])
        .output()
        .unwrap();
    let report = String::from_utf8_lossy(&output.stdout);
    assert!(report.contains("glossary/defined-name"), "{report}");
}
