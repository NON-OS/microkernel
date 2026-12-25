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

//! How long the idle loops rest between two empty looks at the
//! controller: a link with nothing to say (`link/serve.rs`) and a scan
//! that hears nothing (`link/listen.rs`). driver.xhci0 sends no word when
//! the interrupt or bulk IN endpoint completes, so the controller is
//! looked at; a millisecond apart while anything moves, and further apart
//! once nothing has for a while, so a quiet link or an idle controller
//! does not wake the capsule and driver.xhci0 a thousand times a second.
//! A wait on an answer pauses a millisecond still, so the budgets that
//! count its looks stay in milliseconds. A device cannot answer faster
//! than its connection interval, 7.5 ms at the least (Vol 6, Part B,
//! 4.5.1), so the longest rest costs a report no more than one interval.
//! Pure: bt_usb_proofs holds it.

/// Looks a millisecond apart before resting longer: a command's answer,
/// or the next report of a device in use, comes well within it.
pub const QUIET_LOOKS: u32 = 16;
/// The longest rest, in milliseconds.
pub const MOST_MS: u64 = 8;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Rest {
    /// Empty looks in a row since anything was heard or sent.
    quiet: u32,
}

impl Rest {
    pub const fn new() -> Self {
        Self { quiet: 0 }
    }

    /// Something was heard from the controller, or sent to it: the next
    /// looks are a millisecond apart again.
    pub fn heard(&mut self) {
        self.quiet = 0;
    }

    /// The rest before the next look, after one that found nothing:
    /// 1 ms for the first `QUIET_LOOKS`, then 2, 4, and `MOST_MS`.
    pub fn next_ms(&mut self) -> u64 {
        let past = self.quiet.saturating_sub(QUIET_LOOKS);
        self.quiet = self.quiet.saturating_add(1);
        if self.quiet <= QUIET_LOOKS {
            return 1;
        }
        (2u64 << past.min(2)).min(MOST_MS)
    }
}
