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

//! The pace over every window of three request patterns: never more than
//! BURST + span / REFILL_MS documents in a span, and a caller that keeps
//! asking still gets one each REFILL_MS.

use super::pace::{Pace, Shares, BURST, OWN_BURST, OWN_REFILL_MS, REFILL_MS};

const HANDLER: &str = include_str!("../../../../src/syscall/microkernel/attest_doc.rs");
const SPAN_MS: u64 = 20_000;

fn granted(asks: impl Iterator<Item = u64>) -> Vec<u64> {
    let mut pace = Pace::new();
    asks.filter(|&t| pace.take(t)).collect()
}

fn within_bound(times: &[u64]) {
    for (i, &from) in times.iter().enumerate() {
        for (j, &to) in times.iter().enumerate().skip(i) {
            let made = (j - i + 1) as u64;
            assert!(made <= BURST + (to - from) / REFILL_MS, "{made} in [{from}, {to}]");
        }
    }
}

#[test]
fn a_peer_asking_every_millisecond_is_held_to_the_pace() {
    let times = granted(0..SPAN_MS);
    within_bound(&times);
    assert_eq!(times.len() as u64, BURST + (SPAN_MS - 1) / REFILL_MS);
}

#[test]
fn bursts_after_quiet_spells_are_held_to_the_pace() {
    let asks = (0..SPAN_MS).filter(|t| t % 3_700 < 50 || t % 997 == 0);
    within_bound(&granted(asks));
}

#[test]
fn asks_spaced_by_the_refill_are_all_answered() {
    let asks: Vec<u64> = (0..SPAN_MS / REFILL_MS).map(|n| n * REFILL_MS).collect();
    assert_eq!(granted(asks.iter().copied()), asks);
}

#[test]
fn a_clock_that_reads_earlier_earns_nothing() {
    let mut pace = Pace::new();
    assert!((0..BURST).all(|_| pace.take(5_000)));
    assert!(!pace.take(5_000));
    assert!(!pace.take(1_000));
    assert!(pace.take(6_000));
}

#[test]
fn the_handler_paces_before_any_tpm_command() {
    let buffer = HANDLER.find("validate_user_write(out_ptr, reach)").expect("the buffer");
    let turn = HANDLER.find("if !turn() {").expect("the turn");
    let attest = HANDLER.find("match attest(&challenge)").expect("the document");
    assert!(buffer < turn && turn < attest, "a buffer that cannot take it spends no turn");
    assert!(HANDLER.contains("SHARES.lock().take(group, now, &mut PACE.lock())"));
}

#[test]
fn one_process_asking_all_the_time_leaves_half_to_the_others() {
    let (mut pace, mut shares) = (Pace::new(), Shares::<4>::new());
    let (mut mine, mut theirs) = (0u64, 0u64);
    for t in 0..SPAN_MS {
        mine += u64::from(shares.take(7, t, &mut pace));
        if t % OWN_REFILL_MS == 500 {
            theirs += u64::from(shares.take(8, t, &mut pace));
        }
    }
    assert!(mine <= OWN_BURST + SPAN_MS / OWN_REFILL_MS, "{mine}");
    let asked = SPAN_MS / OWN_REFILL_MS;
    assert_eq!(theirs, asked, "another asking within its share is never refused");
}

#[test]
fn a_refused_turn_spends_neither_share() {
    let (mut pace, mut shares) = (Pace::new(), Shares::<2>::new());
    for _ in 0..OWN_BURST {
        assert!(shares.take(7, 0, &mut pace));
    }
    assert!(!shares.take(7, 0, &mut pace), "its own share is spent");
    // The machine's pace kept what the refusal did not take.
    for _ in OWN_BURST..BURST {
        assert!(shares.take(8, 0, &mut pace) || shares.take(9, 0, &mut pace));
    }
    // Machine spent: a share with turns left keeps them.
    let mut dry = Pace::new();
    for t in 0..BURST {
        assert!(dry.take(t));
    }
    let mut own = Shares::<1>::new();
    assert!(!own.take(5, BURST, &mut dry));
    let mut refilled = Pace::new();
    for _ in 0..OWN_BURST {
        assert!(own.take(5, BURST, &mut refilled), "both of its turns are still there");
    }
}

#[test]
fn a_new_process_takes_only_a_whole_share_slot() {
    let (mut pace, mut shares) = (Pace::new(), Shares::<1>::new());
    assert!(shares.take(7, 0, &mut pace));
    assert!(!shares.take(8, 0, &mut pace), "the one slot is 7's, not yet whole");
    let later = OWN_REFILL_MS * OWN_BURST;
    assert!(shares.take(8, later, &mut pace), "7's share is whole again: its slot is free");
}
