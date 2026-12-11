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

use super::pace::{Pace, BURST, REFILL_MS};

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
    let pace = HANDLER.find("if !PACE.lock().take(").expect("the pace");
    let attest = HANDLER.find("match attest(&challenge)").expect("the document");
    assert!(pace < attest);
}
