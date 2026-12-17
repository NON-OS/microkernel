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

//! A reply the kernel refuses leaves its caller to time out with nothing in
//! the log, which is how a reply sent to another capsule went unseen. Settle
//! keeps the result of each send and says a refusal; a development image
//! grants the Debug it is said with. Checked on the shipping source.

const RUNNER: &str = include_str!("../../capsule_nox_settle/src/server/runner.rs");
const UNSENT: &str = include_str!("../../capsule_nox_settle/src/server/unsent.rs");
const MK: &str = include_str!("../../capsule_nox_settle/Capsule.mk");

#[test]
fn no_send_result_is_thrown_away() {
    assert!(!RUNNER.contains("let _ = match to_pid"), "a reply result is discarded");
    assert!(RUNNER.contains("said_unsent(op, rc)"), "a refused reply is not said");
}

#[test]
fn a_refused_reply_is_said_at_powers_of_two() {
    assert!(UNSENT.contains("if !n.is_power_of_two()"));
    assert!(UNSENT.contains("debug_line_if_held"), "said without the Debug check");
}

#[test]
fn only_a_development_image_grants_the_debug_it_is_said_with() {
    let field = |key: &str| {
        MK.lines()
            .find_map(|l| l.split_once(":=").filter(|(k, _)| k.trim() == key))
            .map(|(_, v)| v.trim().to_string())
    };
    assert_eq!(field("CAPSULE_DEV_OPTIONAL_CAPS").as_deref(), Some("0x100"));
    let required = field("CAPSULE_REQUIRED_CAPS").expect("required caps");
    let required = u64::from_str_radix(required.trim_start_matches("0x"), 16).expect("hex");
    assert_eq!(required & 0x100, 0, "Debug on a release image");
}
