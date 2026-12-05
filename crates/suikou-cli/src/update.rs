use anyhow::{bail, Context, Result};
use std::io::Write;
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};

const INSTALLER: &str = include_str!("../../../install.sh");
const INSTALLED_VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn run(requested_release: Option<String>) -> Result<()> {
    if cfg!(windows) {
        bail!("{}", crate::tr!("Windows では update を使えない。GitHub Releases の zip を展開して suikou.exe を置き換える", "update is not available on Windows. Extract the zip from GitHub Releases and replace suikou.exe"
        ));
    }
    let binary = std::env::current_exe()
        .and_then(|path| path.canonicalize())
        .context(crate::tr!(
            "実行中の suikou の場所が分からない",
            "cannot locate the running suikou"
        ))?;
    let binary_dir = binary.parent().context(crate::tr!(
        "suikou の置かれたディレクトリが分からない",
        "cannot determine the directory of suikou"
    ))?;
    let before = modified_time(&binary);

    let arguments = installer_arguments(binary_dir, requested_release.as_deref());
    let status = run_installer(INSTALLER, &arguments)?;
    if !status.success() {
        bail!(
            "{}",
            crate::tr!(
                "更新できなかった。suikou は置き換えていない",
                "the update failed. suikou was not replaced"
            )
        );
    }

    let binary_was_replaced = modified_time(&binary) != before;
    if binary_was_replaced && crate::setup::is_installed_in_home() {
        let setup = Command::new(&binary).arg("setup").status()?;
        if !setup.success() {
            eprintln!(
                "{}",
                crate::tr!(
                    "suikou: 導入したリリースでは、スキルを更新できなかった",
                    "suikou: the installed release could not update the skills"
                )
            );
        }
    }
    Ok(())
}

fn modified_time(path: &Path) -> Option<std::time::SystemTime> {
    std::fs::metadata(path)
        .and_then(|meta| meta.modified())
        .ok()
}

fn installer_arguments(binary_dir: &Path, requested_release: Option<&str>) -> Vec<String> {
    let mut arguments = vec!["--dir".to_string(), binary_dir.display().to_string()];
    match requested_release {
        Some(release) => arguments.extend(["--version".to_string(), release.to_string()]),
        None => arguments.extend([
            "--only-newer-than".to_string(),
            INSTALLED_VERSION.to_string(),
        ]),
    }
    arguments
}

fn run_installer(script: &str, arguments: &[String]) -> Result<ExitStatus> {
    let mut shell = Command::new("sh")
        .args(["-s", "--"])
        .args(arguments)
        .stdin(Stdio::piped())
        .spawn()
        .context(crate::tr!("sh を起動できない", "cannot start sh"))?;
    shell
        .stdin
        .take()
        .context(crate::tr!(
            "sh の標準入力を開けない",
            "cannot open the standard input of sh"
        ))?
        .write_all(script.as_bytes())?;
    Ok(shell.wait()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_a_requested_release_only_a_newer_release_replaces_the_binary() {
        assert_eq!(
            installer_arguments(Path::new("/opt/bin"), None),
            ["--dir", "/opt/bin", "--only-newer-than", INSTALLED_VERSION]
        );
    }

    #[test]
    fn a_requested_release_is_installed_even_when_it_is_older() {
        assert_eq!(
            installer_arguments(Path::new("/opt/bin"), Some("v0.5.0")),
            ["--dir", "/opt/bin", "--version", "v0.5.0"]
        );
    }

    #[cfg(unix)]
    #[test]
    fn the_installer_script_receives_the_arguments() {
        let received = std::env::temp_dir().join(format!("suikou-update-{}", std::process::id()));
        let script = format!("printf '%s\\n' \"$@\" > '{}'", received.display());
        let status = run_installer(&script, &["--dir".into(), "/opt/my bin".into()]).unwrap();
        assert!(status.success());
        assert_eq!(
            std::fs::read_to_string(&received).unwrap(),
            "--dir\n/opt/my bin\n"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_failing_installer_reports_its_exit_status() {
        let status = run_installer("exit 3", &[]).unwrap();
        assert_eq!(status.code(), Some(3));
    }
}
