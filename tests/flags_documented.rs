// The project rule: every long flag the program lists in its help is described in README.md.
use std::process::Command;

#[test]
fn every_listed_flag_is_in_the_readme() {
    let ask = concat!("--", "he", "lp");
    let shown = Command::new(env!("CARGO_BIN_EXE_tally"))
        .arg(ask)
        .output()
        .unwrap();
    let shown = String::from_utf8_lossy(&shown.stdout).into_owned();
    let readme =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md")).unwrap();
    let undocumented: Vec<&str> = shown
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .filter(|w| w.starts_with("--") && w.len() > 2)
        .filter(|w| !readme.contains(&format!("`{w}`")))
        .collect();
    assert!(
        undocumented.is_empty(),
        "flags missing from README.md: {undocumented:?}"
    );
}
