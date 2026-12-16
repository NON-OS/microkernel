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

use super::misses::{counted, open, MAX_MISSES};

/// A holder that loops request and guess: every guess wrong. It arms at most
/// MAX_MISSES codes in a boot, against the million it once could.
#[test]
fn a_guessing_loop_gets_max_misses_codes_and_no_more() {
    let (mut misses, mut armed) = (0u32, 0u32);
    for _ in 0..1_000_000 {
        if !open(misses) {
            continue;
        }
        armed += 1;
        misses = counted(misses, false);
    }
    assert_eq!(armed, MAX_MISSES);
    const { assert!(MAX_MISSES <= 3) };
}

#[test]
fn a_right_code_is_not_a_miss_and_the_count_never_wraps() {
    for misses in [0, 1, MAX_MISSES, u32::MAX - 1, u32::MAX] {
        assert_eq!(counted(misses, true), misses);
        assert!(counted(misses, false) >= misses);
        assert_eq!(open(misses), misses < MAX_MISSES);
    }
    assert_eq!(counted(u32::MAX, false), u32::MAX);
}

#[test]
fn a_wrong_code_is_counted_and_a_closed_boot_arms_nothing() {
    // The rule (pending_rule.rs, extracted and proved) takes the root only
    // on the right code; consent.rs counts each answer to an armed code
    // under the same lock, a miss being an answer that brought no root.
    let consent = include_str!("../../../../src/security/dev_roots/consent.rs");
    let at = |s: &str| consent.find(s).unwrap_or(usize::MAX);
    let lock = at("let mut pending = PENDING.lock();\n    let armed = pending.live;");
    let redeem = at("let root = pending.redeem(answer);");
    let count = at("pending.misses = counted(pending.misses, root.is_some());");
    assert!(lock < redeem && redeem < count && count < usize::MAX);
    assert!(at("if armed {") < count);
    assert!(at("if !open(pending.misses) {") < at("random_u32_secure()"));
    assert!(at("return Err(EnrolError::Closed);") < at("pending.arm(root, challenge);"));
}
