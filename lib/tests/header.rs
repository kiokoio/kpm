//! Checks that `include/kpm.h` and the library name the same functions. The header is written
//! by hand, so this is what catches a function added to one and not the other.
use std::collections::BTreeSet;
use std::fs::{read_dir, read_to_string};
use std::path::Path;

/// Collects the `kpm_` names that come straight after `marker` in some text.
fn names_after(text: &str, marker: &str) -> BTreeSet<String> {
    text.match_indices(marker)
        .map(|(index, _)| {
            text[index + marker.len()..]
                .chars()
                .take_while(|letter| letter.is_ascii_alphanumeric() || *letter == '_')
                .collect::<String>()
        })
        .filter(|name| name.starts_with("kpm_"))
        .collect()
}

/// Reads every Rust file under a directory into one string.
fn read_sources(directory: &Path, into: &mut String) {
    for entry in read_dir(directory).expect("should read the directory") {
        let path = entry.expect("should read the entry").path();
        if path.is_dir() {
            read_sources(&path, into);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            into.push_str(&read_to_string(&path).expect("should read the file"));
        }
    }
}

#[test]
fn test_the_header_and_the_library_name_the_same_functions() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut sources = String::new();
    read_sources(&root.join("src"), &mut sources);
    let exported = names_after(&sources, "extern \"C\" fn ");

    // a declaration in the header is a name followed by `(` at the start of its line or after
    // its return type; the names in comments are followed by `(` too, so comments go first
    let header = read_to_string(root.join("include/kpm.h")).expect("should read the header");
    let mut code = String::new();
    let mut rest = header.as_str();
    while let Some(start) = rest.find("/*") {
        code.push_str(&rest[..start]);
        let end = rest[start..].find("*/").expect("a comment that ends");
        rest = &rest[start + end + 2..];
    }
    code.push_str(rest);
    let declared: BTreeSet<String> = code
        .split(|letter: char| !(letter.is_ascii_alphanumeric() || letter == '_'))
        .filter(|word| word.starts_with("kpm_"))
        .map(str::to_string)
        .collect();

    assert!(
        exported.len() > 30,
        "found only {} exported functions",
        exported.len()
    );
    assert_eq!(declared, exported);
}

#[test]
fn test_the_header_and_the_library_agree_on_the_statuses() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let errors = read_to_string(root.join("src/ffi/errors.rs")).expect("should read");
    let header = read_to_string(root.join("include/kpm.h")).expect("should read the header");

    let mut checked = 0;
    for line in errors
        .lines()
        .filter(|line| line.starts_with("pub const KPM_"))
    {
        // `pub const KPM_OK: i32 = 0;` has to be `#define KPM_OK 0` in the header
        let (name, value) = line["pub const ".len()..]
            .split_once(": i32 = ")
            .expect("a status constant");
        let define = format!("#define {name} {}", value.trim_end_matches(';'));
        assert!(
            header.lines().any(|line| line == define),
            "the header has no `{define}`"
        );
        checked += 1;
    }
    assert_eq!(checked, 10);
}
