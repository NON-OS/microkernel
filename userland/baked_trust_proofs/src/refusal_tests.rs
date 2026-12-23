// NONOS Operating System (AGPL-3.0-or-later)
//! A release kernel refuses a trust set, a policy key, a toolchain records
//! file or an image ceiling named at build time; any other build may take each.

use crate::rule::{refusal, TEST_TRUST};

const DIR: &str = "NONOS_BAKED_TRUST_DIR";
const KEY: &str = "NONOS_DEVICE_POLICY_PUBKEY";
const RECORDS: &str = "NONOS_TOOLCHAIN_RECORDS";
const CEILING: &str = "NONOS_IMAGE_CEILING";

fn named(set: [bool; 4]) -> [(&'static str, bool); 4] {
    [(DIR, set[0]), (KEY, set[1]), (RECORDS, set[2]), (CEILING, set[3])]
}

/// Every choice of the four overrides.
fn every_choice() -> impl Iterator<Item = [bool; 4]> {
    (0u8..16).map(|m| [m & 1 != 0, m & 2 != 0, m & 4 != 0, m & 8 != 0])
}

#[test]
fn the_four_overrides_are_the_ones_held() {
    assert_eq!(TEST_TRUST, [DIR, KEY, RECORDS, CEILING]);
}

#[test]
fn a_release_build_refuses_each_override_and_names_only_those_set() {
    for set in every_choice().filter(|s| s.contains(&true)) {
        let why = refusal(true, &named(set)).expect("an override in a release build");
        for (name, on) in named(set) {
            assert_eq!(why.contains(name), on, "{why}");
        }
    }
}

#[test]
fn a_release_build_with_the_trees_trust_goes_on() {
    assert_eq!(refusal(true, &named([false; 4])), None);
}

#[test]
fn a_build_that_is_not_for_release_may_take_a_test_set() {
    for set in every_choice() {
        assert_eq!(refusal(false, &named(set)), None);
    }
}

#[test]
fn the_build_asks_before_it_reads_the_set() {
    let src = std::fs::read_to_string("../../build_baked_trust.rs").unwrap();
    let decl = &src[src.find("fn declare_baked_trust()").expect("declare")..];
    let at = |s: &str| decl.find(s).unwrap_or_else(|| panic!("no {s}"));
    assert!(at("CARGO_FEATURE_NONOS_RELEASE") < at("refusal(release, &named)"));
    assert!(at("refusal(release, &named)") < at("panic!(\"{why}\")"));
    assert!(at("panic!(\"{why}\")") < at("let manifest ="));
}

#[test]
fn a_named_ceiling_is_read_in_place_of_the_sealed_one_and_held_strict() {
    let src = std::fs::read_to_string("../../build_trust_stage.rs").unwrap();
    let flat: String = src.split_whitespace().collect();
    let at = |s: &str| flat.find(s).unwrap_or_else(|| panic!("no {s}"));
    let sealed =
        "named.clone().unwrap_or_else(||trust.join(\"policy/image_capability_ceiling.bin\"))";
    assert!(at("letnamed=env::var_os(\"NONOS_IMAGE_CEILING\")") < at(sealed));
    assert!(at(sealed) < at("letstrict=named.is_some()||"));
    assert!(at("letstrict=named.is_some()||") < at("rule::ceiling_refusal(strict,"));
}

#[test]
fn the_build_refuses_before_it_reads_the_records() {
    let src = std::fs::read_to_string("../../build_baked_trust.rs").unwrap();
    let decl = &src[src.find("fn declare_baked_trust()").expect("declare")..];
    let at = |s: &str| decl.find(s).unwrap_or_else(|| panic!("no {s}"));
    assert!(at("panic!(\"{why}\")") < at("records::declare_toolchain_records()"));
}

#[test]
fn the_build_refuses_records_the_parser_refuses() {
    let src = std::fs::read_to_string("../../build_toolchain_records.rs").unwrap();
    let flat: String = src.split_whitespace().collect();
    let check =
        "matchnonos_toolchain_bundle::parse_records(&bytes){Ok(records)=>records,Err(e)=>panic!(";
    let budget =
        "matchnonos_toolchain_bundle::hash_bytes(&records){Some(sum)ifsum<=budget=>{}sum=>panic!(";
    let at = |s: &str| flat.find(s).unwrap_or_else(|| panic!("no {s}"));
    assert!(at(check) < at(budget));
    assert!(at(budget) < at("cargo:rustc-env=NONOS_TOOLCHAIN_RECORDS_FILE"));
    assert!(flat.contains("letbudget=nonos_toolchain_bundle::HASH_BUDGET;"));
    let tables =
        "matchnonos_toolchain_bundle::table_bytes(&records){Some(sum)ifsum<=tables=>{}sum=>panic!(";
    assert!(at(budget) < at(tables));
    assert!(at(tables) < at("cargo:rustc-env=NONOS_TOOLCHAIN_RECORDS_FILE"));
    assert!(flat.contains("lettables=nonos_toolchain_bundle::TABLE_BUDGET;"));
}
