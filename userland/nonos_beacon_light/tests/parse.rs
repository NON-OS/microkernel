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

//! The JSON reader holds to the shape the beacon API sends; each answer
//! below is a real one changed in one place.

use nonos_beacon_light::{parse_bootstrap, parse_finality, parse_updates, LightError};

const BOOTSTRAP: &str = include_str!("fixtures/bootstrap_15867904.json");
const FINALITY: &str = include_str!("fixtures/finality_15891912.json");
const UPDATES: &str = include_str!("fixtures/updates_1937.json");

fn finality_with(from: &str, to: &str) -> Option<LightError> {
    assert!(FINALITY.contains(from));
    parse_finality(FINALITY.replacen(from, to, 1).as_bytes()).err()
}

#[test]
fn real_answers_parse() {
    assert!(parse_bootstrap(BOOTSTRAP.as_bytes()).is_ok());
    assert_eq!(parse_updates(UPDATES.as_bytes()).unwrap().len(), 3);
    assert!(parse_finality(FINALITY.as_bytes()).is_ok());
}

#[test]
fn key_named_twice_is_refused() {
    assert_eq!(finality_with("\"slot\":", "\"slot\":\"1\",\"slot\":"), Some(LightError::Json));
}

#[test]
fn version_this_client_does_not_read_is_refused() {
    assert_eq!(
        finality_with("\"version\":\"fulu\"", "\"version\":\"deneb\""),
        Some(LightError::Fork)
    );
}

#[test]
fn escape_in_a_string_is_refused() {
    assert_eq!(
        finality_with("\"signature_slot\":\"", "\"signature_slot\":\"\\u0031"),
        Some(LightError::Json)
    );
}

#[test]
fn trailing_bytes_after_the_answer_are_refused() {
    let longer = format!("{FINALITY}x");
    assert_eq!(parse_finality(longer.as_bytes()).err(), Some(LightError::Json));
}

#[test]
fn slot_past_uint64_is_refused() {
    // Twenty digits, past 18446744073709551615.
    let to = "\"signature_slot\":\"999999999999";
    assert_eq!(finality_with("\"signature_slot\":\"", to), Some(LightError::Json));
}

#[test]
fn base_fee_past_uint256_is_refused() {
    let big = "1".repeat(78);
    let to = format!("\"base_fee_per_gas\":\"{big}");
    assert_eq!(finality_with("\"base_fee_per_gas\":\"", &to), Some(LightError::Json));
}

#[test]
fn branch_one_node_short_is_refused() {
    let short = "\"finality_branch\":[";
    let at = FINALITY.find(short).unwrap() + short.len();
    let first_end = at + FINALITY[at..].find(',').unwrap() + 1;
    let cut = format!("{}{}", &FINALITY[..at], &FINALITY[first_end..]);
    assert_eq!(parse_finality(cut.as_bytes()).err(), Some(LightError::Json));
}

#[test]
fn committee_with_a_key_too_many_is_refused() {
    let from = "\"pubkeys\":[";
    let key = format!("\"0x{}\",", "ab".repeat(48));
    let more = BOOTSTRAP.replacen(from, &format!("{from}{key}"), 1);
    assert_eq!(parse_bootstrap(more.as_bytes()).err(), Some(LightError::Json));
}
