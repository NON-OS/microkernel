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

//! A week of the City open, on the host: once a second its eyes look at a
//! machine of thirty programs, the load they find is written to the live
//! log and folded onto the tape, as the City's look does (app_look.rs),
//! with the room the live log keeps (log_room.rs). The heap is counted as
//! the allocator sees it.

use city_sense::procstat::{ENTRY_LEN, HEADER_LEN, VERSION};
use city_sense::Sense;
use nonos_city::{City, Tape};
use nonos_eventlog::{LogHeader, LogWriter};

use super::counted::live;
use crate::city::log_room::{keep_room, ROOM};

const MIN: u64 = 60;
const HOUR: u64 = 60 * MIN;
const WEEK: u64 = 7 * 24 * HOUR;
/// What the heap may move over a week of an idle machine: a few small blocks.
const SLACK: isize = 4 << 10;
/// What city-hour lets the heap grow over a half hour (rows.toml).
const ROW_BOUND: isize = 100 << 10;

/// A process table of `n` programs, `busy` of `total` ticks spent running.
fn table(total: u64, busy: u64, n: u32) -> Vec<u8> {
    let mut out = vec![0u8; HEADER_LEN + n as usize * ENTRY_LEN];
    let put = |b: &mut [u8], at: usize, v: &[u8]| b[at..at + v.len()].copy_from_slice(v);
    put(&mut out, 0, &total.to_ne_bytes());
    put(&mut out, 8, &n.to_ne_bytes());
    put(&mut out, 12, &VERSION.to_ne_bytes());
    put(&mut out, 16, &(1u64 << 20).to_ne_bytes());
    put(&mut out, 56, &(1u64 << 19).to_ne_bytes());
    put(&mut out, 128, &1u32.to_ne_bytes());
    put(&mut out, 136, &busy.to_ne_bytes());
    for i in 0..n as usize {
        let at = HEADER_LEN + i * ENTRY_LEN;
        let name = format!("capsule_{i}");
        put(&mut out, at, &(i as u32 + 1).to_ne_bytes());
        out[at + 4] = 1;
        out[at + 5] = name.len() as u8;
        put(&mut out, at + 40, name.as_bytes());
    }
    out
}

/// The heap at each half hour of a week, from the end of the first hour,
/// with the machine busy `share(s)` permille in second `s`.
fn week(share: impl Fn(u64) -> u64) -> Vec<isize> {
    let mut log = LogWriter::new(LogHeader { log_id: [7; 16], start_ms: 0 });
    let mut tape = Tape::new(City::new(), 0);
    let mut sense = Sense::new();
    let (mut total, mut busy, mut seen) = (1000, 0, Vec::new());
    for s in 0..=WEEK {
        (total, busy) = (total + 1000, busy + share(s));
        keep_room(&mut log);
        sense.look(&mut log, s * 1000, &table(total, busy, 30), &[], None).unwrap();
        tape.catch_up(log.bytes()).unwrap();
        if s >= HOUR && s % (30 * MIN) == 0 {
            seen.push(live());
        }
    }
    seen
}

/// A machine at rest: a share of 20 to 40 permille, changing every second.
fn idle(s: u64) -> u64 {
    20 + (s.wrapping_mul(2_654_435_761) >> 7) % 21
}

#[test]
fn an_idle_machine_leaves_the_heap_of_a_week_flat() {
    let seen = week(idle);
    let (lo, hi) = seen.iter().fold((isize::MAX, isize::MIN), |(l, h), &b| (l.min(b), h.max(b)));
    assert!(hi - lo <= SLACK, "the heap moved {} KiB over the week", (hi - lo) >> 10);
}

#[test]
fn a_busy_burst_each_five_minutes_grows_the_heap_by_what_it_records() {
    // Two seconds of 400 permille every five minutes: a load written up and
    // one down each time, a week of them.
    let seen = week(|s| if s % (5 * MIN) < 2 { 400 } else { idle(s) });
    for (i, pair) in seen.windows(2).enumerate() {
        let grew = pair[1] - pair[0];
        assert!(grew < ROOM as isize + 4096, "half hour {i} grew {} KiB", grew >> 10);
        assert!(grew < ROW_BOUND, "half hour {i} grew past the row's bound");
    }
    let whole = seen[seen.len() - 1] - seen[0];
    assert!(whole < 256 << 10, "the week grew {} KiB", whole >> 10);
}
