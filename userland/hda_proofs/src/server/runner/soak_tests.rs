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

//! The soak build's hour: a client's stop is held off while the stream runs
//! short of SOAK_MINUTES, and the stream is stopped on the first loop pass
//! after its 65th minute line, with one line said for every minute and no
//! underrun while the self-test keeps the queue fed.

use nonos_libc::logged;

use super::refill::{refill, Refill};
use super::refill_log::MINUTE_BYTES;
use super::serving::{at, playing};
use super::soak::{due, holds, SOAK_MINUTES};
use crate::audio::PcmQueue;
use crate::controller::bdl::PERIOD_BYTES;

const PERIOD: usize = PERIOD_BYTES as usize;

#[test]
fn a_stop_is_held_only_while_a_stream_runs_short_of_its_hour() {
    assert!(holds(true, 0));
    assert!(holds(true, SOAK_MINUTES - 1));
    assert!(!holds(true, SOAK_MINUTES), "the hour is up");
    assert!(!holds(false, 0), "nothing runs to hold");
    assert!(!due(true, SOAK_MINUTES - 1));
    assert!(due(true, SOAK_MINUTES));
    assert!(!due(false, SOAK_MINUTES), "a stopped stream is not stopped twice");
}

#[test]
fn a_fed_stream_ends_on_its_sixty_fifth_minute_with_no_underrun() {
    let p = playing();
    let (mut q, mut rf, from) = (PcmQueue::new(), Refill::new(true), logged().len());
    let mut k: u32 = 0;
    // The hour fits in this many periods; a stream still short of it
    // after them has stopped counting minutes, and the proof fails.
    let periods = SOAK_MINUTES * MINUTE_BYTES / PERIOD_BYTES + 1;
    while !due(true, rf.minutes) {
        assert!(u64::from(k) < periods, "no hour after {k} periods: {} min", rf.minutes);
        assert!(holds(true, rf.minutes), "a stop before the hour is held");
        q.push(&vec![1; PERIOD]);
        k += 1;
        at(&p, (k % 4) * PERIOD as u32, 0);
        refill(&p.d, &mut q, &mut rf);
    }
    let lines: Vec<String> =
        logged()[from..].iter().filter(|l| l.starts_with("[HDA] ")).cloned().collect();
    let minutes: Vec<&String> = lines.iter().filter(|l| l.starts_with("[HDA] playing")).collect();
    assert_eq!(minutes.len() as u64, SOAK_MINUTES, "{minutes:?}");
    assert!(minutes.iter().all(|l| l.contains(" 0 underruns")), "{minutes:?}");
    assert!(minutes[64].starts_with("[HDA] playing: 65 min, "), "{minutes:?}");
    assert!(!lines.iter().any(|l| l.starts_with("[HDA] underrun")), "{lines:?}");
}
