//! The README's API reference names every method the client has, and nothing it does not.

use std::collections::BTreeSet;

/// `client.<resource>().<method>(` calls written in the README.
fn readme_calls() -> BTreeSet<String> {
    let text =
        std::fs::read_to_string(format!("{}/README.md", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let mut calls = BTreeSet::new();
    let mut rest = text.as_str();
    while let Some(i) = rest.find("client.") {
        rest = &rest[i + "client.".len()..];
        let Some(open) = rest.find("().") else {
            continue;
        };
        let resource = &rest[..open];
        if resource.is_empty() || !resource.chars().all(|c| c.is_ascii_lowercase() || c == '_') {
            continue;
        }
        let after = &rest[open + 3..];
        let method: String = after
            .chars()
            .take_while(|c| c.is_ascii_lowercase() || *c == '_' || c.is_ascii_digit())
            .collect();
        if !method.is_empty() && after[method.len()..].starts_with('(') {
            calls.insert(format!("{resource}.{method}"));
        }
    }
    calls
}

/// `pub async fn` names per resource, read from `src/resources/` and mapped to the accessor
/// `Client` exposes for each handle.
fn client_methods() -> BTreeSet<String> {
    let root = env!("CARGO_MANIFEST_DIR");
    let client = std::fs::read_to_string(format!("{root}/src/client.rs")).unwrap();
    let mut methods = BTreeSet::new();
    for entry in std::fs::read_dir(format!("{root}/src/resources")).unwrap() {
        let path = entry.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        let Some(i) = text.find("pub struct ") else {
            continue;
        };
        let handle: String = text[i + 11..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect();
        // `pub fn stocks(&self) -> Stocks<'_>` in client.rs gives the accessor name.
        let marker = format!("-> {handle}<'_>");
        let j = client
            .find(&marker)
            .unwrap_or_else(|| panic!("no accessor for {handle}"));
        let line_start = client[..j].rfind("pub fn ").unwrap() + 7;
        let accessor = &client[line_start..client[line_start..].find('(').unwrap() + line_start];
        for line in text.lines() {
            if let Some(rest) = line.trim().strip_prefix("pub async fn ") {
                let name: String = rest
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                methods.insert(format!("{accessor}.{name}"));
            }
        }
    }
    methods
}

#[test]
fn readme_lists_every_method_and_only_real_ones() {
    let readme = readme_calls();
    let methods = client_methods();
    assert_eq!(
        methods.len(),
        115,
        "the client has one method per Node SDK method"
    );
    let unknown: Vec<_> = readme.difference(&methods).collect();
    assert!(
        unknown.is_empty(),
        "README calls methods that do not exist: {unknown:?}"
    );
    let missing: Vec<_> = methods.difference(&readme).collect();
    assert!(missing.is_empty(), "README does not list: {missing:?}");
}

#[test]
fn readme_and_changelog_use_no_em_dashes() {
    for file in ["README.md", "CHANGELOG.md"] {
        let text =
            std::fs::read_to_string(format!("{}/{file}", env!("CARGO_MANIFEST_DIR"))).unwrap();
        assert!(!text.contains('\u{2014}'), "{file} contains an em dash");
    }
}

#[test]
fn readme_states_the_declared_minimum_rust_version() {
    let declared = env!("CARGO_PKG_RUST_VERSION");
    assert!(!declared.is_empty(), "Cargo.toml declares rust-version");
    let readme =
        std::fs::read_to_string(format!("{}/README.md", env!("CARGO_MANIFEST_DIR"))).unwrap();
    assert!(
        readme.contains(&format!("needs Rust {declared} or newer")),
        "README must say the client needs Rust {declared} or newer"
    );
}

#[test]
fn quick_start_matches_the_compiled_example() {
    let program = include_str!("../README.md")
        .split_once("```rust\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0;
    assert_eq!(program.lines().count(), 10);
    assert!(include_str!("../examples/quickstart.rs")
        .trim_end()
        .ends_with(program));
}
