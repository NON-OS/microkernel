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
//! Looks at the machine become records: the first look starts what is
//! The City and the process list of the kernel agree after every look: the
//! programs the City shows running are exactly the live processes of the
//! table that look read, under the same names. A program the kernel kills
//! between the table and the log tail is ended in the City at once, and the
//! next table agrees.

mod common;

use std::collections::BTreeMap;

use city_sense::procstat::STATE_ZOMBIE;
use city_sense::Sense;
use common::table;
use nonos_city::City;
use nonos_eventlog::{LogHeader, LogReader, LogWriter};

/// A small generator, so every run walks the same tables.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

/// The City as the log so far builds it.
fn city_of(log: &LogWriter) -> City {
    let mut city = City::new();
    for record in LogReader::new(log.bytes()).expect("the log reads") {
        city.apply(&record.expect("every record reads"));
    }
    city
}

/// What the City shows running: pid to name.
fn shown(city: &City) -> BTreeMap<u32, String> {
    city.capsules
        .iter()
        .filter(|c| c.exited_ms.is_none())
        .map(|c| (c.pid, c.name.clone()))
        .collect()
}

/// What the table lists alive: pid to name.
fn listed(procs: &[(u32, u8, String, u64)]) -> BTreeMap<u32, String> {
    procs.iter().filter(|p| p.1 < STATE_ZOMBIE).map(|p| (p.0, p.2.clone())).collect()
}

fn as_rows(procs: &[(u32, u8, String, u64)]) -> Vec<(u32, u8, &str, u64)> {
    procs.iter().map(|(pid, s, n, c)| (*pid, *s, n.as_str(), *c)).collect()
}

#[test]
fn every_look_leaves_the_city_showing_what_the_table_lists() {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let mut log = LogWriter::new(LogHeader { log_id: [3; 16], start_ms: 0 });
    let mut sense = Sense::new();
    let mut next_pid = 1u32;
    let mut alive: Vec<(u32, u8, String, u64)> = Vec::new();
    for look in 0..400u64 {
        // Some end, some become zombies, some start, with pids counting up
        // as the kernel hands them out.
        alive.retain(|_| rng.below(6) != 0);
        for p in alive.iter_mut() {
            if rng.below(10) == 0 {
                p.1 = STATE_ZOMBIE;
            }
        }
        alive.retain(|p| p.1 < STATE_ZOMBIE || rng.below(2) == 0);
        for _ in 0..rng.below(4) {
            let name = format!("app{}", rng.below(9));
            alive.push((next_pid, rng.below(STATE_ZOMBIE as u64) as u8, name, rng.below(64)));
            next_pid += 1;
        }
        let t = 10 * (look + 1);
        let bytes = table(1000 * (look + 1), 400 * (look + 1), &as_rows(&alive));
        sense.look(&mut log, t, &bytes, &[], None).expect("the look writes");
        assert_eq!(shown(&city_of(&log)), listed(&alive), "after look {look}");
    }
}

#[test]
fn a_program_killed_after_the_table_ends_at_once_and_the_next_table_agrees() {
    let mut log = LogWriter::new(LogHeader { log_id: [4; 16], start_ms: 0 });
    let mut sense = Sense::new();
    let both = [(7, 2, "hello", 1), (8, 2, "wm", 1)];
    sense.look(&mut log, 10, &table(1000, 400, &both), &[], Some(b"")).unwrap();

    // The table still lists 7; the tail read after it says the kernel killed it.
    let kill = b"[CAP-KILL] pid=7 capsule=hello syscall=MkDebug(0x44424747) allowlist=manifest:0x1\n";
    sense.look(&mut log, 20, &table(1100, 425, &both), &[], Some(kill)).unwrap();
    let city = city_of(&log);
    assert_eq!(shown(&city).keys().copied().collect::<Vec<_>>(), [8], "7 is ended at once");
    assert!(city.capsules.iter().any(|c| c.pid == 7 && c.killed));

    let after = [(8, 2, "wm", 1)];
    sense.look(&mut log, 30, &table(1200, 450, &after), &[], Some(kill)).unwrap();
    let rows: Vec<(u32, u8, String, u64)> =
        after.iter().map(|(p, s, n, c)| (*p, *s, String::from(*n), *c)).collect();
    assert_eq!(shown(&city_of(&log)), listed(&rows));
}
