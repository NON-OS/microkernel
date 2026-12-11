// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The recipe bytes and digest: the chain domain and text encoding, the
//! environment taken sorted, and every recipe refused that the chain cannot
//! carry or that two environments would share.

use nonos_dev::{Language, Recipe, Unwritten, RECIPE_DOMAIN};

const CHAIN: &str = include_str!("../../../abi/receipt_chain.toml");

fn recipe(argv: &[&str], env: &[(&str, &str)]) -> Recipe {
    Recipe {
        argv: argv.iter().map(|s| s.to_string()).collect(),
        env: env.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
    }
}

#[test]
fn the_domain_and_the_longest_text_are_the_chains() {
    let domain = std::str::from_utf8(RECIPE_DOMAIN).unwrap();
    assert!(CHAIN.contains(&format!("recipe = \"{domain}\"")));
    assert!(CHAIN.contains(&format!("max_text = {}", nonos_dev::MAX_TEXT)));
}

#[test]
fn the_chains_recipe_table_says_what_this_code_writes() {
    let table = toml_table(CHAIN, "[recipe]");
    assert!(table.contains("argv = {type = \"[text] * u16\", order = \"as given\"}"));
    assert!(table.contains("text = \"NAME=value\", order = \"sorted by bytes\""));
    assert!(table.contains("name_must_not_hold = \"=\""));
}

/// The lines of `header` table, up to the next table.
fn toml_table<'a>(doc: &'a str, header: &str) -> &'a str {
    let at = doc.find(header).expect("the table");
    let rest = &doc[at + header.len()..];
    &rest[..rest.find("\n[").unwrap_or(rest.len())]
}

#[test]
fn the_bytes_are_counted_texts_in_order_then_the_sorted_environment() {
    let r = recipe(&["cc", "-o", "a"], &[("B", "2"), ("A", "1")]);
    let mut want = vec![3, 0];
    for t in ["cc", "-o", "a"] {
        want.extend_from_slice(&(t.len() as u16).to_le_bytes());
        want.extend_from_slice(t.as_bytes());
    }
    want.extend_from_slice(&[2, 0]);
    for t in ["A=1", "B=2"] {
        want.extend_from_slice(&(t.len() as u16).to_le_bytes());
        want.extend_from_slice(t.as_bytes());
    }
    assert_eq!(r.encode().unwrap(), want);
}

#[test]
fn the_digest_is_blake3_over_the_domain_then_the_bytes() {
    let r = Recipe::for_language(Language::Go, "notes");
    let mut h = blake3::Hasher::new();
    h.update(b"NONOS.receipt.recipe.v1");
    h.update(&r.encode().unwrap());
    assert_eq!(r.digest().unwrap(), *h.finalize().as_bytes());
}

#[test]
fn the_same_environment_in_another_order_is_the_same_recipe() {
    let a = recipe(&["go", "build"], &[("CGO_ENABLED", "0"), ("GOPROXY", "off")]);
    let b = recipe(&["go", "build"], &[("GOPROXY", "off"), ("CGO_ENABLED", "0")]);
    assert_eq!(a.digest(), b.digest());
    let c = recipe(&["build", "go"], &[("CGO_ENABLED", "0"), ("GOPROXY", "off")]);
    assert_ne!(a.digest(), c.digest(), "arguments keep their order");
}

#[test]
fn what_the_chain_cannot_carry_or_two_environments_share_is_refused() {
    let long = "x".repeat(nonos_dev::MAX_TEXT + 1);
    assert_eq!(recipe(&[&long], &[]).digest(), Err(Unwritten::LongText));
    let many: Vec<&str> = vec!["a"; 70_000];
    assert_eq!(recipe(&many, &[]).digest(), Err(Unwritten::TooMany));
    // ("A=B", "C") and ("A", "B=C") would both be written A=B=C.
    assert_eq!(recipe(&["cc"], &[("A=B", "C")]).digest(), Err(Unwritten::NameWithEquals));
}

#[test]
fn every_language_has_a_recipe_that_names_its_program_or_its_source() {
    for lang in [Language::Rust, Language::C, Language::Go, Language::Python] {
        let r = Recipe::for_language(lang, "notes");
        assert!(r.digest().is_ok(), "{lang:?}");
        assert!(!r.argv.is_empty());
    }
    assert!(Recipe::for_language(Language::C, "notes").argv.contains(&"notes".to_string()));
    let go = Recipe::for_language(Language::Go, "notes");
    assert!(go.env.contains(&("GOPROXY".to_string(), "off".to_string())), "no network");
}
