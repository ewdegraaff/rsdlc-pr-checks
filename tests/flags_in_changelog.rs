// The project rule: every long flag the program lists in its help has an entry in CHANGELOG.md.
use std::process::Command;

#[test]
fn every_listed_flag_has_a_changelog_entry() {
    let ask = concat!("--", "he", "lp");
    let shown = Command::new(env!("CARGO_BIN_EXE_tally"))
        .arg(ask)
        .output()
        .unwrap();
    let shown = String::from_utf8_lossy(&shown.stdout).into_owned();
    let log =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/CHANGELOG.md")).unwrap();
    let missing: Vec<&str> = shown
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .filter(|w| w.starts_with("--") && w.len() > 2)
        .filter(|w| !log.contains(&format!("`{w}`")))
        .collect();
    assert!(
        missing.is_empty(),
        "flags with no CHANGELOG.md entry: {missing:?}"
    );
}
