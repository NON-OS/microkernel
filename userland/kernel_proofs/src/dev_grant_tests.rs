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

//! `nonos dev grant` on the rule of the kernel and slot: one capability at a
//! time, as the phrase of a manifest names it, and only one the ceiling holds, grants never past the ceiling, and
//! one request at a time, answered once, held two minutes against another,
//! and a loop of wrong answers slowed and capped (consent_throttle.rs).

#[path = "../../../src/security/dev_grants/grant_rule.rs"]
mod grant_rule;
#[path = "../../../src/security/consent_throttle.rs"]
mod consent_throttle;
/* Asked ceiling and bit are read by dev_grants/consent.rs, not mounted here. */
#[allow(dead_code)]
#[path = "../../../src/security/dev_grants/pending.rs"]
mod pending;

use consent_throttle::{LONGEST_WAIT_MS, OPEN_ASKS_PER_BOOT};
use grant_rule::{after_grant, may_ask};
use pending::{arm, redeem, Asked, Held};

/* bits_of and word_of are nonos_dev, used by its manifest, not by these tests. */
#[allow(dead_code)]
#[path = "../../nonos_dev/src/words.rs"]
mod words;

#[test]
fn the_units_are_the_phrases_a_manifest_speaks() {
    let mut kernel = grant_rule::UNITS.to_vec();
    let mut phrases: Vec<u64> = words::WORDS.iter().map(|(_, b)| *b).collect();
    kernel.sort_unstable();
    phrases.sort_unstable();
    assert_eq!(kernel, phrases);
}

#[test]
fn one_whole_unit_the_ceiling_holds_may_be_asked_and_nothing_else() {
    let all = grant_rule::UNITS.iter().fold(0, |a, u| a | u);
    for unit in grant_rule::UNITS {
        assert!(may_ask(all, unit));
        assert!(!may_ask(all & !unit, unit), "not one the ceiling lacks");
    }
    // A part of a unit, two units at once, or nothing, is no grant.
    assert!(!may_ask(u64::MAX, 1 << 11), "one graphics bit of four");
    assert!(!may_ask(u64::MAX, (1 << 2) | (1 << 6)));
    assert!(!may_ask(u64::MAX, 0));
}

#[test]
fn grants_only_grow_by_the_unit_and_never_pass_the_ceiling() {
    for ceiling in [0u64, 0x59, 0x7845d, u64::MAX] {
        for granted in [0u64, 0x4, 0x7800, 0x40] {
            for unit in grant_rule::UNITS {
                let after = after_grant(ceiling, granted, unit);
                assert_eq!(after & !ceiling, 0, "within the ceiling");
                if may_ask(ceiling, unit) && granted & !ceiling == 0 {
                    assert_eq!(after, granted | unit, "the unit is added, nothing else");
                }
            }
        }
    }
}

fn asked(n: u8) -> Asked {
    Asked { digest: [n; 32], ceiling: 0x59, bit: 0x40 }
}

#[test]
fn one_request_waits_answered_once_held_against_another_and_throttled() {
    // The slot is one static: this test alone touches it, in this order.
    assert_eq!(arm(asked(1), 123_456, 1_000), Ok(()));
    assert_eq!(arm(asked(2), 654_321, 1_000 + 119_999), Err(Held::Busy), "a live request is held");
    assert!(redeem(111_111, 2_000).is_none(), "a wrong code is refused");
    assert!(redeem(123_456, 2_000).is_none(), "and the request is gone with it");
    assert_eq!(arm(asked(3), 222_222, 2_999), Err(Held::Wait), "a second after a wrong code");
    assert_eq!(arm(asked(3), 222_222, 5_000), Ok(()));
    assert_eq!(arm(asked(4), 333_333, 5_000 + 120_000), Ok(()), "after two minutes another may ask");
    let got = redeem(333_333, 125_000).expect("the code shown");
    assert_eq!(got.digest, [4; 32]);
    assert!(redeem(333_333, 125_000).is_none(), "one answer per request");

    // The attack: request, answer wrong, request again as soon as allowed.
    // Three requests above were not confirmed; one was.
    let (mut now, mut guesses) = (200_000u64, 2u32);
    for i in 0..1_000_000u32 {
        match arm(asked(5), 999_999, now) {
            Ok(()) => {
                assert!(redeem(i % 999_999, now).is_none());
                guesses += 1;
            }
            Err(Held::Wait) => now += 1_000,
            Err(Held::Spent) => break,
            Err(Held::Busy) => unreachable!("every request is answered at once"),
        }
    }
    assert_eq!(guesses, OPEN_ASKS_PER_BOOT, "at most this many codes a boot");
    assert!(now >= 200_000 + 50 * LONGEST_WAIT_MS, "and the waits reach an hour");
}

const SPAWN: &str = include_str!(
    "../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_child.rs"
);

#[test]
fn a_grant_is_added_after_the_tag_is_proved_and_held_to_the_ceiling_with_the_rest() {
    let at = |needle: &str| SPAWN.find(needle).unwrap_or_else(|| panic!("{needle}"));
    let proof = at("proved(elf, trailer, requested_caps)?");
    let grants = at("requested_caps | crate::security::dev_grants::granted(&measurement)");
    let admit = at("rules::local_admit(true, asked, held)");
    assert!(proof < grants && grants < admit);
    assert_eq!(SPAWN.matches("local_admit(").count(), 1, "one admission, of the sum");
}
