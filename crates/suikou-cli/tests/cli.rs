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
        assert!(
            String::from_utf8_lossy(&output.stdout).contains("最新である"),
            "{release} over {installed}"
        );
        assert!(!dir.join("suikou").exists(), "{release} over {installed}");
    }
}

#[test]
fn update_refuses_extra_arguments_instead_of_passing_them_to_the_installer() {
    let output = Command::new(env!("CARGO_BIN_EXE_suikou"))
        .args(["update", "--dir", "/tmp"])
        .output()
        .unwrap();
    assert!(!output.status.success());
}

#[test]
fn the_installer_reports_in_english_outside_a_japanese_locale() {
    let dir = empty_dir("english");
    let output = install_unless_newer_in_locale("v0.6.0", "0.7.0", &dir, "en_US.UTF-8");
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("already up to date"));
}

#[test]
fn errors_follow_the_locale() {
    for (locale, expected) in [
        ("ja_JP.UTF-8", "--format は md、json、text のいずれかとする"),
        ("en_US.UTF-8", "--format must be md, json or text"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_suikou"))
            .args(["check", "--format", "bogus", "README.md"])
            .env("SUIKOU_LANG", locale)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(expected),
            "{locale}"
        );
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
    assert!(help_in_locale(&["--help"], "ja_JP.UTF-8").contains("統合レポートを出力する"));
    assert!(help_in_locale(&["check", "--help"], "ja_JP.UTF-8").contains("exit code だけを返す"));
}

#[test]
fn the_report_follows_the_locale_and_not_the_language_of_the_document() {
    let document = empty_dir("report").join("document.md");
    std::fs::write(&document, "# Title\n\nThe tool currently reads one file.\n").unwrap();
    for (locale, expected) in [
        ("ja_JP.UTF-8", "時点に依存する語を使っている"),
        ("en_US.UTF-8", "A word depends on the time of writing"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_suikou"))
            .arg("check")
            .arg(&document)
            .args(["--lang", "en"])
            .env("SUIKOU_LANG", locale)
            .output()
            .unwrap();
        assert!(
            String::from_utf8_lossy(&output.stdout).contains(expected),
            "{locale}: {}",
            String::from_utf8_lossy(&output.stdout)
        );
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
