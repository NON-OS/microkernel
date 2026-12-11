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

//! A fault while the owner stops the other CPUs (NKA-2026-045). The send
//! came back as STOPPING, which went to the wipe through the send again; a
//! send that faults every time, as on a damaged APIC mapping, never reached
//! the wipe. The owner now marks SIGNALLING before the send, and a fault
//! from there goes to the wipe alone.

use super::stage::{next, word, Next, IDLE, SIGNALLING, STOPPING, WIPING};

const END: &str = include_str!("../../../../src/boot/panic/end.rs");

#[test]
fn a_fault_while_signalling_goes_to_the_wipe_alone_for_the_owner_only() {
    for owner in 1..=8 {
        for me in 1..=8 {
            let want = if owner == me { Next::WipeOnly } else { Next::Park };
            assert_eq!(next(word(SIGNALLING, owner), me), want, "{owner} {me}");
        }
    }
}

#[test]
fn every_stage_and_owner_is_answered_and_the_wipe_is_never_restarted() {
    for stage in [IDLE, STOPPING, WIPING, SIGNALLING] {
        for owner in 0..=8u64 {
            for me in 1..=8 {
                let n = next(word(stage, owner), me);
                if stage == WIPING {
                    assert_eq!(n, Next::Park);
                }
                if n == Next::Wipe {
                    assert!(stage == STOPPING && owner == me);
                }
            }
        }
    }
}

#[test]
fn the_owner_marks_signalling_before_it_sends_and_the_wipe_alone_sends_nothing() {
    let off = &END[END.find("fn wipe_and_off(me: u64) -> ! {").expect("wipe_and_off")..];
    let mark = off.find("STAGE.store(word(SIGNALLING, me), Ordering::Release);").expect("the mark");
    let send = off.find("crate::smp::send_panic_ipi();").expect("the send");
    assert!(mark < send);
    let only = &END[END.find("Next::WipeOnly => {").expect("the arm")..];
    let only = &only[..only.find('}').expect("its end")];
    assert!(only.contains("wipe(me)") && !only.contains("send_panic_ipi"));
}
