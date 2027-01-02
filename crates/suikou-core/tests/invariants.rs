use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn files_under(dir: &Path, extension: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(current) = pending.pop() {
        for entry in std::fs::read_dir(&current).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|e| e == extension) {
                found.push(path);
            }
        }
    }
    found
}

fn code_without_line_comments(source: &str) -> String {
    source
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn read_toml(path: &Path) -> toml::Value {
    toml::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn only_the_tokenizer_calls_lindera() {
    let lindera_path = regex::Regex::new(r"\blindera(_[a-z_]+)?::").unwrap();
    let mut the_tokenizer_calls_lindera = false;
    for file in files_under(&repository_root().join("crates"), "rs") {
        let code = code_without_line_comments(&std::fs::read_to_string(&file).unwrap());
        if file.ends_with("suikou-core/src/tokenizer.rs") {
            the_tokenizer_calls_lindera = lindera_path.is_match(&code);
            continue;
        }
        assert!(
            !lindera_path.is_match(&code),
            "{} calls lindera directly. Go through the Morphology trait",
            file.display()
        );
    }
    assert!(the_tokenizer_calls_lindera);
}

fn dependency_versions(manifest: &toml::Value) -> Vec<(String, String)> {
    let mut tables = Vec::new();
    for key in ["dependencies", "dev-dependencies", "build-dependencies"] {
        tables.extend(manifest.get(key));
        tables.extend(manifest.get("workspace").and_then(|w| w.get(key)));
    }
    let mut versions = Vec::new();
    for table in tables {
        for (name, spec) in table.as_table().unwrap() {
            let version = match spec {
                toml::Value::String(version) => Some(version.as_str()),
                other => other.get("version").and_then(|v| v.as_str()),
            };
            if let Some(version) = version {
                versions.push((name.clone(), version.to_string()));
            }
        }
    }
    versions
}

#[test]
fn every_dependency_version_is_pinned_exactly() {
    let root = repository_root();
    let mut pinned = 0;
    for manifest in [
        "Cargo.toml",
        "crates/suikou-core/Cargo.toml",
        "crates/suikou-cli/Cargo.toml",
    ] {
        for (name, version) in dependency_versions(&read_toml(&root.join(manifest))) {
            assert!(
                version.starts_with('='),
                "{manifest}: {name} = \"{version}\" is not pinned with ="
            );
            pinned += 1;
        }
    }
    assert!(pinned > 0);
}

#[test]
fn a_rejected_metric_or_rule_is_not_implemented() {
    let root = repository_root();
    let baselines = read_toml(&root.join("corpus/baselines.toml"));
    let rejected: Vec<&String> = baselines["rejected"].as_table().unwrap().keys().collect();
    assert!(!rejected.is_empty());

    for profile in ["oss", "service"] {
        let path = root.join(format!("crates/suikou-core/profiles/{profile}.toml"));
        let thresholds = read_toml(&path);
        let thresholds = thresholds["thresholds"].as_table().unwrap();
        for name in &rejected {
            assert!(
                !thresholds.contains_key(name.as_str()),
                "{profile} has a threshold for the rejected metric {name}"
            );
        }
    }
    for file in files_under(&root.join("crates"), "rs") {
        if file.ends_with("tests/invariants.rs") {
            continue;
        }
        let code = code_without_line_comments(&std::fs::read_to_string(&file).unwrap());
        for name in &rejected {
            assert!(
                !code.contains(&format!("\"{name}\"")),
                "{} implements the rejected {name}",
                file.display()
            );
        }
    }
}

#[test]
fn every_document_of_the_site_declares_its_doctype() {
    let documents = files_under(&repository_root().join("docs/content"), "md");
    assert!(!documents.is_empty());
    for document in documents {
        let text = std::fs::read_to_string(&document).unwrap();
        let front_matter = text
            .strip_prefix("---\n")
            .and_then(|rest| rest.split_once("\n---"))
            .map(|(front_matter, _)| front_matter)
            .unwrap_or("");
        assert!(
            front_matter
                .lines()
                .any(|line| line.starts_with("doctype:") && line.len() > "doctype:".len() + 1),
            "{} has no doctype in its front matter",
            document.display()
        );
    }
}

fn javascript_string_array(source: &str, name: &str) -> Vec<String> {
    let start = source
        .find(&format!("const {name} = ["))
        .unwrap_or_else(|| panic!("{name} is not defined"));
    let body = &source[start..start + source[start..].find("];").unwrap()];
    let string_literal = regex::Regex::new(r#"^\s*"([^"]+)",?\s*$"#).unwrap();
    body.lines()
        .filter_map(|line| string_literal.captures(line))
        .map(|captures| captures[1].to_string())
        .collect()
}

#[test]
fn the_textlint_preset_lists_the_same_time_dependent_words() {
    let patterns = std::fs::read_to_string(
        repository_root()
            .join("packages/textlint-rule-preset-tech-maintainability/src/lib/patterns.js"),
    )
    .unwrap();
    assert_eq!(
        javascript_string_array(&patterns, "TIME_DEPENDENT_JA"),
        suikou_core::rules::TIME_DEPENDENT_JA
    );
    let english = regex::Regex::new(r"/\\b\((currently\|[^/]+)\)\\b/")
        .unwrap()
        .captures(&patterns)
        .expect("the English pattern is not defined")[1]
        .to_string();
    let english = english.replace(
        "in the (?:near )?future",
        "in the future|in the near future",
    );
    assert_eq!(
        english.split('|').collect::<BTreeSet<_>>(),
        BTreeSet::from_iter(suikou_core::rules::TIME_DEPENDENT_EN.iter().copied())
    );
}

#[test]
fn the_reference_implementation_reports_no_japanese_word_outside_the_list() {
    let reference = std::fs::read_to_string(repository_root().join("research/mcheck.py")).unwrap();
    let pattern = regex::Regex::new(r"(?m)^M6_JA = re\.compile\(r'([^']+)'\)")
        .unwrap()
        .captures(&reference)
        .expect("M6_JA is not defined")[1]
        .to_string();
    // 現在(?:は|も) becomes 現在は|現在も.
    let stem_with_endings = regex::Regex::new(r"([^|()]+)\(\?:([^()]+)\)").unwrap();
    let words = stem_with_endings.replace_all(&pattern, |group: &regex::Captures| {
        let endings = group[2].split('|');
        let words: Vec<String> = endings.map(|e| format!("{}{e}", &group[1])).collect();
        words.join("|")
    });
    for word in words.split('|') {
        assert!(
            suikou_core::rules::TIME_DEPENDENT_JA.contains(&word),
            "the reference reports {word}, which the list does not"
        );
    }
}

#[test]
fn the_metrics_documents_list_every_time_dependent_word() {
    for (language, words) in [
        ("ja", suikou_core::rules::TIME_DEPENDENT_JA),
        ("en", suikou_core::rules::TIME_DEPENDENT_JA),
        ("ja", suikou_core::rules::TIME_DEPENDENT_EN),
        ("en", suikou_core::rules::TIME_DEPENDENT_EN),
    ] {
        let path = repository_root().join(format!("docs/content/{language}/metrics.md"));
        let text = std::fs::read_to_string(&path).unwrap();
        for word in words {
            assert!(
                text.contains(&format!("`{word}`")),
                "{} does not list `{word}`",
                path.display()
            );
        }
    }
}
