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

//! The advice of the failed screen follows the disk: a swap says so, with
//! nothing written to either disk when no write was sent; a stop before
//! any write says the disk holds what it held; the rest by the table and
//! by whether it was an update. Each text fits four lines as well.

#[path = "../../capsule_install/src/install/ui/screens/failed_text.rs"]
mod failed_text;

use crate::installer_layout_tests::{bodies, wrapped};
use failed_text::UPDATE_STOPPED;
use failed_text::{advice, Advice, Stop};
use failed_text::{
    KEPT, LOST, RETRY_OTHER, RETRY_READBACK, RETRY_SWAPPED, RETRY_TABLE, RETRY_UPDATE,
};
use failed_text::{RETRY_UPDATE_READBACK, SWAPPED, SWAPPED_BEFORE, UNTOUCHED, UPDATE_READBACK};

#[test]
fn each_stop_gets_the_advice_of_its_disk() {
    for (table, update) in [(false, false), (true, false), (false, true), (true, true)] {
        assert_eq!(advice(Stop::Swapped, true, table, update), Advice::Swapped);
        assert_eq!(advice(Stop::Swapped, false, table, update), Advice::SwappedBefore);
        assert_eq!(advice(Stop::Kept, false, table, update), Advice::Kept);
        assert_eq!(advice(Stop::Other, false, table, update), Advice::Untouched);
        assert_eq!(advice(Stop::Lost, false, table, update), Advice::Untouched);
    }
    assert_eq!(advice(Stop::Lost, true, false, false), Advice::Lost);
    assert_eq!(advice(Stop::Lost, true, false, true), Advice::UpdateReadback);
    assert_eq!(advice(Stop::Other, true, true, false), Advice::Readback);
    assert_eq!(advice(Stop::Other, true, false, false), Advice::Table);
    assert_eq!(advice(Stop::Other, true, true, true), Advice::UpdateReadback);
    assert_eq!(advice(Stop::Other, true, false, true), Advice::UpdateStopped);
}

#[test]
fn every_advice_fits_four_lines() {
    let now = format!("{SWAPPED} 1023.9 GB were written before it stopped.");
    let all = [RETRY_TABLE, RETRY_READBACK, RETRY_UPDATE, UPDATE_STOPPED, UPDATE_READBACK];
    let more =
        [RETRY_UPDATE_READBACK, SWAPPED_BEFORE, RETRY_SWAPPED, KEPT, UNTOUCHED, RETRY_OTHER, LOST];
    for b in bodies() {
        for text in all.into_iter().chain(more).chain([now.as_str()]) {
            let lines = wrapped(&b.m, b.w, text);
            assert!(lines <= 4, "{}: {lines} lines of \"{text}\"", b.at);
        }
    }
}
