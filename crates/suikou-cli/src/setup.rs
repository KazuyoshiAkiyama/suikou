use crate::hook;
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

struct BundledFile {
    path_under_claude_dir: &'static str,
    contents: &'static str,
}

macro_rules! bundled {
    ($path:literal) => {
        BundledFile {
            path_under_claude_dir: $path,
            contents: include_str!(concat!("../../../", $path)),
        }
    };
}

const BUNDLED_FILES: [BundledFile; 8] = [
    bundled!("skills/suikou/SKILL.md"),
    bundled!("skills/suikou/review_tree.py"),
    bundled!("skills/ja-style/SKILL.md"),
    bundled!("skills/ja-style/examples.md"),
    bundled!("skills/en-style/SKILL.md"),
    bundled!("skills/en-style/examples.md"),
    bundled!("skills/figures/SKILL.md"),
    bundled!("agents/suikou-writer.md"),
];

pub struct Installed {
    pub claude_dir: PathBuf,
    pub settings: PathBuf,
    pub hook_was_added: bool,
}

pub fn run(into_this_project: bool) -> Result<()> {
    let claude_dir = if into_this_project {
        PathBuf::from(".claude")
    } else {
        home_dir()?.join(".claude")
    };
    let installed = install_into(&claude_dir)?;
    println!(
        "{}",
        crate::tr!(
            "suikou: スキルとエージェントを {} へ配置した",
            "suikou: installed the skills and the agent into {}",
            installed.claude_dir.display()
        )
    );
    if installed.hook_was_added {
        println!(
            "{}",
            crate::tr!(
                "suikou: hook を {} へ登録した",
                "suikou: registered the hook in {}",
                installed.settings.display()
            )
        );
    } else {
        println!(
            "{}",
            crate::tr!(
                "suikou: hook は {} に登録済みである",
                "suikou: the hook is already registered in {}",
                installed.settings.display()
            )
        );
    }
    Ok(())
}

pub fn is_installed_in_home() -> bool {
    home_dir().is_ok_and(|home| {
        home.join(".claude")
            .join(BUNDLED_FILES[0].path_under_claude_dir)
            .exists()
    })
}

fn home_dir() -> Result<PathBuf> {
    ["HOME", "USERPROFILE"]
        .iter()
        .find_map(|name| std::env::var_os(name).filter(|value| !value.is_empty()))
        .map(PathBuf::from)
        .context(crate::tr!(
            "ホームディレクトリが分からない。--project を付けて、このリポジトリへ配置する",
            "cannot determine the home directory. Pass --project to install into this repository"
        ))
}

fn install_into(claude_dir: &Path) -> Result<Installed> {
    let settings_path = claude_dir.join("settings.json");
    let (settings, hook_was_added) = with_suikou_hook(read_settings(&settings_path)?)
        .with_context(|| {
            crate::tr!(
                "{} の形が想定と違う",
                "{} has an unexpected shape",
                settings_path.display()
            )
        })?;

    for file in &BUNDLED_FILES {
        let path = claude_dir.join(file.path_under_claude_dir);
        std::fs::create_dir_all(path.parent().expect("配置先のディレクトリ"))?;
        std::fs::write(&path, file.contents)
            .with_context(|| crate::tr!("{} へ書けない", "cannot write to {}", path.display()))?;
    }
    if hook_was_added {
        let text = serde_json::to_string_pretty(&settings)? + "\n";
        std::fs::write(&settings_path, text).with_context(|| {
            crate::tr!(
                "{} へ書けない",
                "cannot write to {}",
                settings_path.display()
            )
        })?;
    }
    Ok(Installed {
        claude_dir: claude_dir.to_path_buf(),
        settings: settings_path,
        hook_was_added,
    })
}

fn read_settings(path: &Path) -> Result<Value> {
    if !path.exists() {
        return Ok(json!({}));
    }
    let text = std::fs::read_to_string(path)
        .with_context(|| crate::tr!("{} を読めない", "cannot read {}", path.display()))?;
    if text.trim().is_empty() {
        return Ok(json!({}));
    }
    serde_json::from_str(&text).with_context(|| {
        crate::tr!(
            "{} を JSON として読めない。書き換えない",
            "cannot read {} as JSON. It is left unchanged",
            path.display()
        )
    })
}

fn with_suikou_hook(mut settings: Value) -> Result<(Value, bool)> {
    let Some(root) = settings.as_object_mut() else {
        bail!(
            "{}",
            crate::tr!(
                "最上位がオブジェクトではない",
                "the top level is not an object"
            )
        );
    };
    let Some(hooks) = root
        .entry("hooks")
        .or_insert_with(|| json!({}))
        .as_object_mut()
    else {
        bail!(
            "{}",
            crate::tr!("hooks がオブジェクトではない", "hooks is not an object")
        );
    };
    let Some(post_tool_use) = hooks
        .entry("PostToolUse")
        .or_insert_with(|| json!([]))
        .as_array_mut()
    else {
        bail!(
            "{}",
            crate::tr!(
                "hooks.PostToolUse が配列ではない",
                "hooks.PostToolUse is not an array"
            )
        );
    };
    let already_registered = post_tool_use
        .iter()
        .flat_map(|entry| entry["hooks"].as_array().into_iter().flatten())
        .any(|hook| hook["command"] == hook::POST_TOOL_USE_COMMAND);
    if already_registered {
        return Ok((settings, false));
    }
    post_tool_use.push(hook::post_tool_use_entry());
    Ok((settings, true))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn empty_claude_dir(test_name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("suikou-setup-{}-{test_name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn hook_commands(settings: &Value) -> Vec<&str> {
        settings["hooks"]["PostToolUse"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|entry| entry["hooks"].as_array().into_iter().flatten())
            .filter_map(|hook| hook["command"].as_str())
            .collect()
    }

    #[test]
    fn the_hook_is_added_to_empty_settings() {
        let (settings, added) = with_suikou_hook(json!({})).unwrap();
        assert!(added);
        assert_eq!(hook_commands(&settings), ["suikou hook post-tool-use"]);
        assert_eq!(settings["hooks"]["PostToolUse"][0]["matcher"], "Write|Edit");
    }

    #[test]
    fn other_settings_and_other_hooks_are_kept_in_their_order() {
        let before = json!({
            "zeta": 1,
            "hooks": { "PostToolUse": [{ "matcher": "Bash", "hooks": [{ "type": "command", "command": "other" }] }] },
            "alpha": 2
        });
        let (settings, added) = with_suikou_hook(before).unwrap();
        assert!(added);
        assert_eq!(
            hook_commands(&settings),
            ["other", "suikou hook post-tool-use"]
        );
        let keys: Vec<&String> = settings.as_object().unwrap().keys().collect();
        assert_eq!(keys, ["zeta", "hooks", "alpha"]);
    }

    #[test]
    fn a_hook_that_is_already_registered_is_not_added_again() {
        let (once, _) = with_suikou_hook(json!({})).unwrap();
        let (twice, added) = with_suikou_hook(once.clone()).unwrap();
        assert!(!added);
        assert_eq!(once, twice);
    }

    #[test]
    fn settings_of_an_unexpected_shape_are_refused() {
        assert!(with_suikou_hook(json!([])).is_err());
        assert!(with_suikou_hook(json!({ "hooks": { "PostToolUse": "x" } })).is_err());
    }

    #[test]
    fn skills_the_agent_and_the_hook_are_installed_into_the_directory() {
        let dir = empty_claude_dir("install");
        install_into(&dir).unwrap();
        for skill in ["suikou", "ja-style", "en-style", "figures"] {
            let text =
                std::fs::read_to_string(dir.join("skills").join(skill).join("SKILL.md")).unwrap();
            assert!(text.contains(&format!("name: {skill}")), "{skill}");
        }
        assert!(dir.join("skills/suikou/review_tree.py").is_file());
        for skill in ["ja-style", "en-style"] {
            assert!(
                dir.join("skills").join(skill).join("examples.md").is_file(),
                "{skill}"
            );
        }
        let agent = std::fs::read_to_string(dir.join("agents/suikou-writer.md")).unwrap();
        assert!(agent.contains("name: suikou-writer"));
        let settings: Value =
            serde_json::from_str(&std::fs::read_to_string(dir.join("settings.json")).unwrap())
                .unwrap();
        assert_eq!(hook_commands(&settings), ["suikou hook post-tool-use"]);
    }

    #[test]
    fn settings_that_cannot_be_parsed_are_left_untouched() {
        let dir = empty_claude_dir("broken");
        std::fs::write(dir.join("settings.json"), "{ broken").unwrap();
        assert!(install_into(&dir).is_err());
        assert_eq!(
            std::fs::read_to_string(dir.join("settings.json")).unwrap(),
            "{ broken"
        );
    }
}
