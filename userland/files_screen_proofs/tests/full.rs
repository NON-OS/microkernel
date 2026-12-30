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

//! The NØNOS Drive's space as Files says it: the free space first and
//! plainly once the vfs sends its budget, "Full" when none is left with the
//! bar at its end, the file-slot line kept for a vfs that sends no budget,
//! and every write the store refuses for room said as the disk being full.

use files_screen_proofs::fm::full_words::{no_space, said, FULL, SOME_FULL};
use files_screen_proofs::fm::home_stor_text::detail;
use files_screen_proofs::fm::sidebar_usage::{fill_pct, occupancy};
use files_screen_proofs::fm::state::State;
use nonos_app_skeleton::clients::vfs::{errmsg, NO_SPACE};

const GIB: u64 = 1 << 30;

fn with(usage: Option<(u32, u64, u32)>, space: Option<(u64, u64)>) -> State {
    let mut s = State::new();
    s.usage = usage;
    s.space = space;
    s
}

#[test]
fn the_free_space_is_said_first_and_plainly() {
    let s = with(Some((120, 3 * GIB, 4096)), Some((4 * GIB, GIB + GIB / 4)));
    assert_eq!(occupancy(&s), "1.2G free of 4.0G · 120 files");
    assert_eq!(detail(&s, 0, "/"), occupancy(&s), "the Home card says the same");
    assert_eq!(fill_pct(&s), 68, "the bar is the share of bytes in use");
}

#[test]
fn a_full_drive_says_full_and_fills_its_bar() {
    let s = with(Some((900, 4 * GIB, 4096)), Some((4 * GIB, 0)));
    assert_eq!(occupancy(&s), "Full: no space left of 4.0G");
    assert_eq!(fill_pct(&s), 100);
}

#[test]
fn a_vfs_that_sends_no_budget_keeps_the_slot_line() {
    let s = with(Some((10, 2048, 100)), None);
    assert_eq!(occupancy(&s), "10 of 100 files · 2.0K used");
    assert_eq!(fill_pct(&s), 10);
    let s = with(Some((10, 2048, 100)), Some((0, 0)));
    assert_eq!(occupancy(&s), "10 of 100 files · 2.0K used", "a budget of 0 states nothing");
    assert_eq!(with(None, Some((GIB, 1))).space, Some((GIB, 1)));
    assert_eq!(occupancy(&with(None, Some((GIB, 1)))), "usage unavailable");
}

#[test]
fn free_past_the_budget_never_reads_as_more_than_empty() {
    let s = with(Some((0, 0, 10)), Some((GIB, 2 * GIB)));
    assert_eq!(fill_pct(&s), 0);
}

#[test]
fn a_write_refused_for_room_says_there_is_no_room_where_it_goes() {
    assert_eq!(errmsg(-28), NO_SPACE);
    assert!(no_space(errmsg(-28)));
    assert_eq!(said(errmsg(-28)), FULL);
    assert_eq!(said(errmsg(-2)), b"not found", "any other refusal is said as it was");
    assert!(!no_space(errmsg(-19)));
    assert!(FULL.starts_with(b"No room left where it goes"));
    for words in [FULL, SOME_FULL] {
        let text = core::str::from_utf8(words).unwrap();
        // The store answers full in memory too, where no disk is written.
        assert!(!text.to_lowercase().contains("disk"), "{text}");
        assert!(text.contains("no room left") || text.contains("No room left"), "{text}");
        assert!(text.ends_with("delete files to make room"), "{text}");
    }
}
