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

//! The console account of a stream: its first marks, its totals each minute
//! while it plays, and its totals at stop.

use alloc::format;

use nonos_libc::slice::bytes::debug_line;

use super::refill::Refill;

/*
 * The serial console hears about a stream at its first period played, its
 * first underrun, once per minute of stream time in which it played, and at
 * stop. Every other period is only counted, so a long playback writes one
 * line a minute and an idle stream none, and a run cut short before its
 * stop still leaves the totals of its last minute.
 */
pub(super) const REFILL_MARK: &str = "[HDA] refill\n";
pub(super) const UNDERRUN_MARK: &str =
    "[HDA] underrun: the queue ran dry; counted, totals each minute and at stop\n";

/// One minute of the one format the driver plays (`codec/format.rs`
/// PLAYBACK): 48 000 frames a second of two 16-bit samples.
pub(super) const MINUTE_BYTES: u64 = 48_000 * 2 * 2 * 60;

impl Refill {
    /// One line with the totals of this run, if it played anything, then a fresh
    /// count for the next run.
    pub(super) fn report(&mut self) {
        let p = self.periods;
        if p.any() {
            let line = format!(
                "[HDA] stream stop: {} periods played, {} underruns\n",
                p.played, p.underruns
            );
            debug_line(line.as_ref());
        }
        self.reset();
    }

    /// The totals so far, once a minute has passed, if anything played in it.
    pub(super) fn running(&mut self) {
        let p = self.periods;
        if p.played != self.told {
            self.told = p.played;
            let line = format!(
                "[HDA] playing: {} min, {} periods played, {} underruns\n",
                self.minutes, p.played, p.underruns
            );
            debug_line(line.as_ref());
        }
    }
}

pub(super) fn mark(s: &str) {
    debug_line(s.as_ref());
}
