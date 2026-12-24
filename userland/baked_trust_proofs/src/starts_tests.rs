// NONOS Operating System (AGPL-3.0-or-later)
//! The refusals of the start table a kernel build bakes (ADR 0024, the
//! table page): each rule alone breaks the row, in the order the page names.

use crate::starts_rule::{manifest_caps, names_of, row_refusal, Row, Set, Signed, CEILING};

const LIMIT: u64 = 256 << 20;

fn row() -> Row<'static> {
    Row {
        program: "clang",
        bundle: "llvm",
        end: Some(8192),
        span: Some(1 << 20),
        manifest: [7; 32],
    }
}

fn signed() -> Signed {
    Signed { hash: [7; 32], caps: Some(CEILING) }
}

fn under(families: &[&str], row: &Row<'_>, s: Option<&Signed>, taken: &[String]) -> Option<String> {
    let set = Set {
        records: &[("llvm", 1 << 20), ("python", 1 << 20)],
        trees: &[("tool.clang", Some("llvm")), ("tool.cc-test", None)],
        taken,
        families,
        limit: LIMIT,
    };
    row_refusal(row, s, &set)
}

fn why(row: &Row<'_>, signed: Option<&Signed>, taken: &[String]) -> Option<String> {
    under(&["driver", "net"], row, signed, taken)
}

#[test]
fn a_row_that_keeps_every_rule_is_baked() {
    assert_eq!(why(&row(), Some(&signed()), &[]), None);
}

#[test]
fn a_bundle_with_no_baked_record_is_refused() {
    let r = Row { bundle: "go", ..row() };
    assert!(why(&r, Some(&signed()), &[]).expect("refused").contains("no baked record"));
}

#[test]
fn a_range_past_the_body_is_refused() {
    for end in [Some((1 << 20) + 1), None] {
        let r = Row { end, ..row() };
        assert!(why(&r, Some(&signed()), &[]).expect("refused").contains("passes the body"));
    }
    assert_eq!(why(&Row { end: Some(1 << 20), ..row() }, Some(&signed()), &[]), None);
}

#[test]
fn an_image_and_scratch_past_the_class_is_refused() {
    for span in [Some(LIMIT + 1), None] {
        let r = Row { span, ..row() };
        assert!(why(&r, Some(&signed()), &[]).expect("refused").contains("scratch pass"));
    }
    assert_eq!(why(&Row { span: Some(LIMIT), ..row() }, Some(&signed()), &[]), None);
}

#[test]
fn a_service_with_no_tree_or_a_tree_of_another_bundle_is_refused() {
    let no_tree = Row { program: "lld", ..row() };
    assert!(why(&no_tree, Some(&signed()), &[]).expect("refused").contains("no tool tree"));
    let other = Row { bundle: "python", ..row() };
    assert!(why(&other, Some(&signed()), &[]).expect("refused").contains("no tool tree"));
    let none = Row { program: "cc-test", ..row() };
    assert!(why(&none, Some(&signed()), &[]).expect("refused").contains("no tool tree"));
}

#[test]
fn a_missing_manifest_or_a_hash_of_another_is_refused() {
    assert!(why(&row(), None, &[]).expect("refused").contains("no capsules/tc-clang"));
    let other = Signed { hash: [8; 32], ..signed() };
    assert!(why(&row(), Some(&other), &[]).expect("refused").contains("hash is not of"));
}

#[test]
fn a_manifest_past_the_ceiling_or_with_no_caps_is_refused() {
    for bit in (0..64).map(|b| 1u64 << b).filter(|b| b & CEILING == 0) {
        let past = Signed { caps: Some(CEILING | bit), ..signed() };
        assert!(why(&row(), Some(&past), &[]).expect("refused").contains("pass the ceiling"));
    }
    let short = Signed { caps: None, ..signed() };
    assert!(why(&row(), Some(&short), &[]).expect("refused").contains("has no caps"));
}

#[test]
fn a_name_or_namespace_taken_by_a_tool_or_a_spawn_site_is_refused() {
    for name in names_of("clang") {
        let taken = [name.clone()];
        let refused = why(&row(), Some(&signed()), &taken).expect("refused");
        assert!(refused.contains(&name), "{refused}");
    }
    assert_eq!(why(&row(), Some(&signed()), &["tool.clang-x".into(), "tool".into()]), None);
}

#[test]
fn a_name_under_a_family_or_a_family_itself_is_refused() {
    for family in ["tool", "tool.clang", "endpoint", "systems.nonos"] {
        let refused = under(&[family], &row(), Some(&signed()), &[]).expect("refused");
        assert!(refused.contains("is taken"), "{family}: {refused}");
    }
    assert_eq!(under(&["too", "tool.clan", "systems.non"], &row(), Some(&signed()), &[]), None);
    assert_eq!(names_of("cc").len(), 11);
    assert!(names_of("cc").contains(&"endpoint.tool.cc.3.reply".to_string()));
}

#[test]
fn the_caps_of_a_committed_manifest_are_read_from_its_header() {
    let m = std::fs::read("../../nonos-data/trust/capsules/acpi.manifest.bin").expect("manifest");
    assert_eq!(manifest_caps(&m), Some(0x0a00_0005_8018 | 0x100));
    assert_eq!(manifest_caps(&m[..60]), None);
    assert_eq!(manifest_caps(&[]), None);
}
