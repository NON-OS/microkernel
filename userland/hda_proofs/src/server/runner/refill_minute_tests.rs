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

//! The totals said once per minute of stream time while a stream plays: a
//! minute is 11 520 000 bytes of 48 kHz 16-bit stereo, so the 1407th period
//! of 8 KiB is the first past it. A minute in which nothing played says
//! nothing, and a dry spell is still one underrun in the line.

use nonos_libc::logged;

use super::refill::{refill, Refill};
use super::refill_log::MINUTE_BYTES;
use super::serving::{at, playing};
use crate::audio::PcmQueue;
use crate::controller::bdl::PERIOD_BYTES;

const PERIOD: usize = PERIOD_BYTES as usize;
const FIRST_PAST_A_MINUTE: u32 = 1407;

/// Runs `periods` refills, one period each, the client feeding a whole
/// period before each of the first `fed`; the lines said that start `[HDA] playing`.
fn run(periods: u32, fed: u32) -> Vec<String> {
    let p = playing();
    let (mut q, mut rf, from) = (PcmQueue::new(), Refill::new(true), logged().len());
    for k in 1..=periods {
        if k <= fed {
            q.push(&vec![1; PERIOD]);
        }
        at(&p, (k % 4) * PERIOD as u32, 0);
        refill(&p.d, &mut q, &mut rf);
    }
    let lines = logged()[from..].to_vec();
    lines.into_iter().filter(|l| l.starts_with("[HDA] playing")).collect()
}

#[test]
fn the_minute_falls_on_the_period_that_passes_it() {
    let period = PERIOD_BYTES;
    assert!(u64::from(FIRST_PAST_A_MINUTE - 1) * period < MINUTE_BYTES);
    assert!(u64::from(FIRST_PAST_A_MINUTE) * period >= MINUTE_BYTES);
}

#[test]
fn a_minute_played_says_its_totals_once() {
    let lines = run(FIRST_PAST_A_MINUTE - 1, u32::MAX);
    assert!(lines.is_empty(), "{lines:?}");
    let lines = run(FIRST_PAST_A_MINUTE + 100, u32::MAX);
    let want = format!("[HDA] playing: 1 min, {FIRST_PAST_A_MINUTE} periods played, 0 underruns");
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with(&want), "{lines:?}");
}

#[test]
fn an_idle_minute_says_nothing() {
    let lines = run(2 * FIRST_PAST_A_MINUTE, 0);
    assert!(lines.is_empty(), "{lines:?}");
}

#[test]
fn a_dry_spell_is_one_underrun_and_the_minutes_after_it_are_quiet() {
    let lines = run(3 * FIRST_PAST_A_MINUTE, 100);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].starts_with("[HDA] playing: 1 min, 100 periods played, 1 underruns"));
}
