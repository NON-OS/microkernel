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

//! The notices that wait for a place on the panel: put at the back as they
//! come, and up from the front, each for its whole time from when it goes
//! up, as one up leaves. Past `MAX_WAITING` the notices are counted, and
//! the count goes up as a notice of its own, so none is lost unsaid.

use super::super::toast::{Toast, UptimeMs, TOAST_LIFETIME_MS};
use super::super::NotifyLevel;
use super::queue::ToastQueue;

/// Said for the notices that came while all those waiting were full.
pub const UNSHOWN: &str = "notices came too fast to show";

impl ToastQueue {
    /// `toast` at the back of those that wait, or counted when they are full.
    pub(super) fn wait(&mut self, toast: Toast) {
        match self.waiting.iter_mut().find(|w| w.is_none()) {
            Some(slot) => *slot = Some(toast),
            None => self.unshown = self.unshown.saturating_add(1),
        }
    }

    /// The notices that wait put up, oldest first, while the panel has room,
    /// then the count of those not kept; whether any went up.
    pub(super) fn come_up(&mut self, now: UptimeMs) -> bool {
        let mut up = false;
        while self.entries.iter().any(|e| e.is_none()) {
            let Some(first) = self.waiting[0].take() else { break };
            self.waiting.rotate_left(1);
            self.put_up(first.shown_from(now));
            up = true;
        }
        if self.unshown > 0 && self.waiting[0].is_none() && self.entries.iter().any(|e| e.is_none())
        {
            let mut line = [0u8; 48];
            let n = said_unshown(self.unshown, &mut line);
            self.unshown = 0;
            self.put_up(Toast::new(&line[..n], NotifyLevel::Warn, now, TOAST_LIFETIME_MS));
            up = true;
        }
        up
    }
}

/// "12 more notices came too fast to show" into `out`; its length.
fn said_unshown(n: u32, out: &mut [u8; 48]) -> usize {
    let mut digits = [0u8; 10];
    let mut d = digits.len();
    let mut v = n.max(1);
    while v > 0 {
        d -= 1;
        digits[d] = b'0' + (v % 10) as u8;
        v /= 10;
    }
    let mut k = 0;
    for part in [&digits[d..], b" more ", UNSHOWN.as_bytes()] {
        let take = part.len().min(out.len() - k);
        out[k..k + take].copy_from_slice(&part[..take]);
        k += take;
    }
    k
}
