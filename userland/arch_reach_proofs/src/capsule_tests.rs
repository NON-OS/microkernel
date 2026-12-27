// NONOS Operating System (AGPL-3.0-or-later)
//! nonos-ci/arch-reach/capsules.txt names capsules the catalogue has and
//! user targets the tree has, each once, so an excuse cannot outlive its
//! capsule or name a target the lane never builds.

use crate::ledger::{parse, Row};

const TARGETS: [&str; 3] = ["x86_64-nonos-user", "aarch64-nonos-user", "riscv64-nonos-user"];
const TARGET_FILES: [&str; 3] = [
    "../../userland/x86_64-nonos-user.json",
    "../../userland/aarch64-nonos-user.json",
    "../../userland/riscv64-nonos-user.json",
];

/// The manifest of each capsule, as the inputs of this crate name them
/// (tools/nix/inputs.py, GLOBS).
const MANIFESTS: &str = "userland/capsule_*/Cargo.toml";

/// Every capsule directory the catalogue names (tools/nix/capsules.json).
fn catalogue() -> Vec<String> {
    let text = std::fs::read_to_string("../../tools/nix/capsules.json").unwrap();
    let dirs: Vec<String> = text
        .lines()
        .filter_map(|l| l.trim().strip_prefix("\"dir\": \""))
        .filter_map(|l| l.strip_suffix("\","))
        .map(String::from)
        .collect();
    assert!(dirs.len() > 100, "the catalogue was not read: {}", dirs.len());
    dirs
}

/// Why a row is wrong, or None.
fn refuse(dirs: &[String], row: &Row) -> Option<String> {
    if !dirs.contains(&row.key) {
        return Some(format!("{}: no such capsule", row.key));
    }
    let targets: Vec<&str> = row.value.split(',').collect();
    for (i, t) in targets.iter().enumerate() {
        if !TARGETS.contains(t) {
            return Some(format!("{}: no user target {t}", row.key));
        }
        if targets[..i].contains(t) {
            return Some(format!("{}: {t} named twice", row.key));
        }
    }
    None
}

fn refusals(text: &str) -> Vec<String> {
    let rows = parse(text).unwrap_or_else(|e| panic!("capsules.txt: {e:?}"));
    let dirs = catalogue();
    rows.iter().filter_map(|r| refuse(&dirs, r)).collect()
}

#[test]
fn every_excused_capsule_and_target_exists() {
    assert!(TARGET_FILES.iter().all(|f| std::path::Path::new(f).is_file()));
    let text = std::fs::read_to_string("../../nonos-ci/arch-reach/capsules.txt").unwrap();
    assert_eq!(refusals(&text), Vec::<String>::new());
}

#[test]
fn a_row_for_a_gone_capsule_is_refused() {
    let found = refusals("userland/capsule_gone aarch64-nonos-user\n    why\n");
    assert_eq!(found, vec!["userland/capsule_gone: no such capsule".to_string()]);
}

#[test]
fn an_unknown_or_repeated_target_is_refused() {
    let row = |v: &str| format!("userland/capsule_nonos_install {v}\n    why\n");
    assert_eq!(refusals(&row("mips-nonos-user")).len(), 1);
    assert_eq!(refusals(&row("aarch64-nonos-user,aarch64-nonos-user")).len(), 1);
    assert_eq!(refusals(&row("aarch64-nonos-user,riscv64-nonos-user")), Vec::<String>::new());
}

/// The capsule whose tree `dir` is built from, by its Cargo.toml taking
/// another capsule's build script (`build = "../capsule_x/build.rs"`), or None.
fn built_from(dir: &str) -> Option<String> {
    let name = dir.strip_prefix("userland/capsule_")?;
    // A capsule of a program that is not Rust has no manifest.
    let toml = std::fs::read_to_string(format!("../../{}", MANIFESTS.replace('*', name))).ok()?;
    let line = toml.lines().find_map(|l| l.trim().strip_prefix("build = \"../"))?;
    let (other, rest) = line.split_once('/')?;
    (rest == "build.rs\"").then(|| format!("userland/{other}"))
}

/// Each capsule built from another's tree is excused for the same targets
/// as that capsule, and the box is one: the tree hosts guests where the
/// kernel does, whichever of the two builds it.
fn unlike_their_tree(text: &str, dirs: &[String]) -> Vec<String> {
    let rows = parse(text).unwrap_or_else(|e| panic!("capsules.txt: {e:?}"));
    let excused = |d: &str| {
        let mut t: Vec<String> = rows
            .iter()
            .filter(|r| r.key == d)
            .flat_map(|r| r.value.split(',').map(String::from).collect::<Vec<_>>())
            .collect();
        t.sort();
        t
    };
    dirs.iter()
        .filter_map(|d| built_from(d).map(|other| (d, other)))
        .filter(|(d, other)| excused(d) != excused(other.as_str()))
        .map(|(d, other)| {
            format!(
                "{d}: excused for {:?}, its tree {other} for {:?}",
                excused(d),
                excused(other.as_str())
            )
        })
        .collect()
}

#[test]
fn a_capsule_built_from_another_tree_shares_its_excuses() {
    let dirs = catalogue();
    assert_eq!(built_from("userland/capsule_linux_box").as_deref(), Some("userland/capsule_linux"));
    let text = std::fs::read_to_string("../../nonos-ci/arch-reach/capsules.txt").unwrap();
    assert_eq!(unlike_their_tree(&text, &dirs), Vec::<String>::new());
}

#[test]
fn a_box_without_the_excuse_of_its_tree_is_refused() {
    let dirs = catalogue();
    let text = std::fs::read_to_string("../../nonos-ci/arch-reach/capsules.txt").unwrap();
    let without: String = {
        let mut out = String::new();
        let mut skip = false;
        for l in text.lines() {
            if !l.starts_with(' ') {
                skip = l.starts_with("userland/capsule_linux_box ");
            }
            if !skip {
                out.push_str(l);
                out.push('\n');
            }
        }
        out
    };
    let found = unlike_their_tree(&without, &dirs);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].starts_with("userland/capsule_linux_box: excused for []"), "{found:?}");
}

/// The make rules that give the personality the inputs of its vendor table:
/// the Linux userland and the guest policies.
const TABLE_INPUTS: [&str; 2] =
    ["../../userland/linux_userland/Policies.mk", "../../userland/linux_guests/GuestPolicies.mk"];

/// Each line that gives capsule_linux an input of the table but not the box.
fn box_left_out(mk: &str) -> Vec<String> {
    mk.lines()
        .filter(|l| l.starts_with("$(linux_BIN)") || l.contains(" $(linux_BIN)"))
        .filter(|l| !l.contains("$(linux_box_BIN)"))
        .map(String::from)
        .collect()
}

#[test]
fn the_box_is_given_what_its_tree_is_given() {
    for f in TABLE_INPUTS {
        let mk = std::fs::read_to_string(f).unwrap();
        assert!(mk.contains("$(linux_box_BIN)"), "{f}");
        assert_eq!(box_left_out(&mk), Vec::<String>::new(), "{f}");
    }
    let old = "$(linux_BIN): export NONOS_LINUX_USERLAND := x\n";
    assert_eq!(box_left_out(old).len(), 1);
}
