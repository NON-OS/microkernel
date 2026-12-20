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

//! The presence read of a table is the set of live processes a whole parse
//! finds: the same pids, in order, whatever order the table holds them in,
//! with zombies left out; and it changes when a process starts, ends or
//! turns zombie, and not when only its counts do.

mod common;

use city_sense::procstat::{parse, presence, STATE_ZOMBIE};
use common::table;

fn live_by_parse(bytes: &[u8]) -> Vec<u32> {
    let snap = parse(bytes).expect("a table this reader knows");
    let mut pids: Vec<u32> =
        snap.procs.iter().filter(|p| p.state < STATE_ZOMBIE).map(|p| p.pid).collect();
    pids.sort_unstable();
    pids
}

#[test]
fn presence_is_the_live_set_a_whole_parse_finds() {
    let t = table(
        900,
        300,
        &[(21, 2, "shell", 4096), (7, 3, "compositor", 9000), (40, STATE_ZOMBIE, "gone", 0)],
    );
    assert_eq!(presence(&t), Some(live_by_parse(&t)));
    assert_eq!(presence(&t), Some(vec![7, 21]));
}

#[test]
fn presence_changes_with_the_processes_not_their_counts() {
    let a = table(900, 300, &[(7, 3, "compositor", 9000), (21, 2, "shell", 4096)]);
    let busier = table(1900, 310, &[(21, 3, "shell", 8192), (7, 2, "compositor", 9100)]);
    let started = table(
        1900,
        310,
        &[(7, 3, "compositor", 9000), (21, 2, "shell", 4096), (33, 2, "terminal", 512)],
    );
    let ended = table(1900, 310, &[(7, 3, "compositor", 9000)]);
    let zombie = table(1900, 310, &[(7, 3, "compositor", 9000), (21, STATE_ZOMBIE, "shell", 0)]);
    assert_eq!(presence(&a), presence(&busier), "only counts changed");
    for (what, t) in [("started", &started), ("ended", &ended), ("turned zombie", &zombie)] {
        assert_ne!(presence(&a), presence(t), "a process {what}");
    }
    assert_eq!(presence(&a[..10]), None, "a cut header");
}
