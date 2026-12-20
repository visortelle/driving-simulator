//! Every number the game ships says where it comes from (the plan's ground rule "Every number has a source"; rule 8
//! of docs/driving-simulator/system-model.md). Each data file under `data/vehicles`, `traffic`, `rules`, `worlds`
//! and `exercises` opens with a comment that gives the source, the licence, the date and the grade of its values,
//! each after its label: `Source:`, `Licence:`, `Date:` with the date written YYYY-MM-DD, and `Grade:` or
//! `Grades:`. The files are found by listing the folders, so a new file is held to it too.

use std::path::{Path, PathBuf};

/// The folders under `data/` whose files carry the game's values.
const FOLDERS: [&str; 5] = ["vehicles", "traffic", "rules", "worlds", "exercises"];

/// The four fields, each with the labels that may introduce it.
const FIELDS: [(&str, &[&str]); 4] = [
    ("Source", &["Source:"]),
    ("Licence", &["Licence:"]),
    ("Date", &["Date:"]),
    ("Grade", &["Grade:", "Grades:"]),
];

#[test]
fn every_data_file_states_the_source_licence_date_and_grade_of_its_values() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let mut failures = Vec::new();
    let mut read = 0;
    for folder in FOLDERS {
        let mut files = Vec::new();
        toml_files(&data.join(folder), &mut files);
        assert!(!files.is_empty(), "no .toml file under data/{folder}");
        files.sort();
        for path in files {
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let missing = missing(&first_comment(&text));
            if !missing.is_empty() {
                let name = path.strip_prefix(&data).unwrap().to_string_lossy();
                failures.push(format!(
                    "data/{}: no {}",
                    name.replace('\\', "/"),
                    missing.join(", no ")
                ));
            }
            read += 1;
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {read} data files do not state the source, licence, date and grade of their values in their first \
         comment (the # lines before the first key), each after its label (Source:, Licence:, Date: with the date \
         as YYYY-MM-DD, Grade: or Grades:):\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// The check on texts made for it: a field counts only inside the first comment, after its own label at the start
/// of a word, with text after the label, and `Date:` with a date written YYYY-MM-DD.
#[test]
fn the_check_names_each_field_the_first_comment_lacks() {
    let none: [&str; 0] = [];
    let full = "# What this is.\n#\n# Source: a measurement. Licence: values written for this\n# project. \
                Date: 2026-12-07. Grades: D = a choice.\n\nkey = 1\n";
    assert_eq!(missing(&first_comment(full)), none);
    let late = "# Source: a measurement. Licence: ours. Date: 2026-12-07.\nkey = 1\n# Grade: D\n";
    assert_eq!(missing(&first_comment(late)), ["Grade"]);
    let empty = "# Source: Licence: ours. Date: 7 December 2026. Grade:\nkey = 1\n";
    assert_eq!(missing(&first_comment(empty)), ["Source", "Date", "Grade"]);
    let near = "# Sources: x. licence: x. LastDate: 2026-12-07. Upgrade: D.\nkey = 1\n";
    assert_eq!(
        missing(&first_comment(near)),
        ["Source", "Licence", "Date", "Grade"]
    );
}

/// Every `.toml` file under `folder`, at any depth.
fn toml_files(folder: &Path, files: &mut Vec<PathBuf>) {
    let entries = std::fs::read_dir(folder).unwrap_or_else(|e| panic!("{}: {e}", folder.display()));
    for entry in entries {
        let path = entry.unwrap().path();
        if path.is_dir() {
            toml_files(&path, files);
        } else if path.extension().is_some_and(|ext| ext == "toml") {
            files.push(path);
        }
    }
}

/// A file's first comment: its `#` lines before the first key (blank lines among them allowed), without the `#`,
/// joined into one line, so a label and its text may wrap.
fn first_comment(text: &str) -> String {
    let mut lines = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() {
            continue;
        }
        let Some(comment) = line.strip_prefix('#') else {
            break;
        };
        lines.push(comment.trim());
    }
    lines.join(" ")
}

/// The fields `comment` does not give, in the order of `FIELDS`.
fn missing(comment: &str) -> Vec<&'static str> {
    FIELDS
        .iter()
        .filter(|(field, labels)| !labels.iter().any(|label| gives(comment, field, label)))
        .map(|(field, _)| *field)
        .collect()
}

/// Whether `comment` has `label` at the start of a word with text after it that is not another label, and, for
/// the date, a date written YYYY-MM-DD right after the label.
fn gives(comment: &str, field: &str, label: &str) -> bool {
    comment.match_indices(label).any(|(at, _)| {
        let word_start = comment[..at]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric());
        let rest = comment[at + label.len()..].trim_start();
        let text = !rest.is_empty()
            && !FIELDS
                .iter()
                .flat_map(|(_, labels)| labels.iter())
                .any(|other| rest.starts_with(other));
        word_start && text && (field != "Date" || starts_with_date(rest))
    })
}

/// Whether `text` starts with a date written YYYY-MM-DD.
fn starts_with_date(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() >= 10
        && bytes[..10].iter().enumerate().all(|(i, byte)| match i {
            4 | 7 => *byte == b'-',
            _ => byte.is_ascii_digit(),
        })
}

#[test]
fn the_mirrors_and_the_manuals_drawing_have_sources_and_grades() {
    for text in [
        include_str!("../../../data/vehicles/sedan.toml"),
        include_str!("vehicles/manual.toml"),
        include_str!("vehicles/three-axle.toml"),
    ] {
        let header = first_comment(text);
        assert!(missing(&header).is_empty());
        let (_, mirrors) = header
            .split_once("Source: mirrors")
            .expect("mirror provenance");
        assert!(missing(&format!("Source: {mirrors}")).is_empty());
        assert!(
            mirrors.contains("SPEC-sim-vehicles")
                && mirrors.contains("Date: 2026-12-13")
                && mirrors.contains("Grade: D")
        );
    }
    let manual = first_comment(include_str!("vehicles/manual.toml"));
    assert!(manual.contains("2026-12-11") && manual.contains("sedan.toml"));
}
