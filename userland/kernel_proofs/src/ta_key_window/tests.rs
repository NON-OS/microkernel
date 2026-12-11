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

use super::rule::key_in_window;

const DISPATCH: &str = include_str!("../../../../src/security/nonos_id_cert/verify/dispatch.rs");
const SIGN: &str = include_str!("../../../../nonos-sign/src/verify/cert.rs");
const DECODE: &str = include_str!("../../../../src/security/nonos_trust_anchor/decode/keys.rs");

/// (from, until, now, in window), the table nonos-sign cert_window_tests
/// pins for its own key_in_window.
const TABLE: [(u64, u64, Option<u64>, bool); 9] = [
    (1_000, 2_000, Some(999), false),
    (1_000, 2_000, Some(1_000), true),
    (1_000, 2_000, Some(1_999), true),
    (1_000, 2_000, Some(2_000), false),
    (1_000, 2_000, Some(u64::MAX), false),
    (1_000, 2_000, None, true),
    (1_000, 0, Some(u64::MAX), true),
    (1_000, 0, Some(1_000), true),
    (1_000, 0, Some(999), false),
];

#[test]
fn the_kernel_window_matches_the_table() {
    for (from, until, now, want) in TABLE {
        assert_eq!(key_in_window(from, until, now), want, "{from} {until} {now:?}");
    }
}

#[test]
fn the_kernel_and_the_tool_state_the_same_rule() {
    let rule = "ts >= valid_from_ms && (valid_until_ms == 0 || ts < valid_until_ms)";
    let tool = "ts >= key.valid_from_ms && (key.valid_until_ms == 0 || ts < key.valid_until_ms)";
    assert!(SIGN.contains(tool), "nonos-sign's key_in_window changed");
    let src = include_str!("../../../../src/security/nonos_id_cert/verify/key_window.rs");
    assert!(src.contains(rule), "the kernel's rule changed");
    assert!(DISPATCH.contains("key_in_window(key.valid_from_ms, key.valid_until_ms, now_ms)"));
    assert!(DECODE.contains("valid_until_ms != 0 && valid_until_ms <= valid_from_ms"), "0 admitted");
}
