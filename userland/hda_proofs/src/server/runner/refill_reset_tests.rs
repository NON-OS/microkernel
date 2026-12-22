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
//! Naming the machine's audio when it cannot play.
//! A stream started again begins from a clean refill: from the first
//! period, with no periods counted, and with the position buffer trusted
//! again even though the run before had dropped it for LPIB.

use super::refill::{refill, Refill};
use super::serving::{at, playing};
use crate::audio::PcmQueue;
use crate::controller::bdl::PERIOD_BYTES;

const PERIOD: usize = PERIOD_BYTES as usize;

#[test]
fn a_reset_refills_from_the_first_period_by_the_buffer_again() {
    let p = playing();
    assert!(p.d.posbuf_va.is_some(), "the board gives no position buffer");
    let (mut q, mut rf) = (PcmQueue::new(), Refill::new(true));
    // A buffer that reads zero while LPIB moves is dropped for LPIB.
    (0..3).for_each(|_| assert_eq!(q.push(&vec![1; PERIOD]), PERIOD));
    at(&p, 3 * PERIOD as u32, 0);
    refill(&p.d, &mut q, &mut rf);
    (rf.minutes, rf.told) = (5, 7);
    rf.reset();
    let p0 = &rf.periods;
    assert_eq!((p0.played, p0.underruns, p0.refilled), (0, 0, 0), "periods kept");
    assert_eq!((rf.minutes, rf.told), (0, 0), "the totals were kept");
    // The next run's buffer moves and LPIB does not.
    (0..2).for_each(|_| assert_eq!(q.push(&vec![9; PERIOD]), PERIOD));
    at(&p, 0, 2 * PERIOD as u32);
    refill(&p.d, &mut q, &mut rf);
    let got: Vec<u8> = (0..4).map(|k| p.b.pcm.wrote8(k * PERIOD)).collect();
    assert_eq!(got, [9, 9, 1, 0], "not refilled from the first period by the buffer");
}

#[test]
fn a_fresh_refill_follows_a_buffer_that_moves_while_lpib_reads_zero() {
    let p = playing();
    let (mut q, mut rf) = (PcmQueue::new(), Refill::new(true));
    assert_eq!(q.push(&vec![4; PERIOD]), PERIOD);
    at(&p, 0, PERIOD as u32);
    refill(&p.d, &mut q, &mut rf);
    assert_eq!(p.b.pcm.wrote8(0), 4, "the position buffer was not read");
}
