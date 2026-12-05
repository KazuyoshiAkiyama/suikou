use std::path::Path;

fn repository_file(path: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn the_readmes_show_excerpts_of_the_example_files() {
    for (readme, lang) in [("README.md", "ja"), ("README.en.md", "en")] {
        let readme_text = repository_file(readme);
        for side in ["before", "after"] {
            let example = repository_file(&format!("examples/before-after/{side}.{lang}.md"));
            let shown_in_readme = readme_text
                .split("````markdown\n")
                .skip(1)
                .filter_map(|after_fence| after_fence.split("````").next());
            assert!(
                shown_in_readme
                    .into_iter()
                    .any(|excerpt| example.contains(excerpt)),
                "{readme} shows no excerpt of {side}.{lang}.md"
            );
        }
    }
}
