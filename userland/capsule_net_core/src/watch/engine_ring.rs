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
//! Ringing one waiter, and owing it a retry when its inbox is full.

use super::super::doorbell::encode;
use super::super::table::Ready;
use super::Hop;

impl<const CAP: usize> Hop<CAP> {
    /// Ring `tid` with what it has yet to be told; one that could not be
    /// sent is owed a retry on the next sweep.
    pub(super) fn ring(
        &mut self,
        tid: u32,
        port: u32,
        buf: &mut [u8],
        send: &mut impl FnMut(u32, &[u8]) -> bool,
    ) {
        let mut out = [Ready { token: 0, bits: 0 }; CAP];
        let Some((seq, n, more)) = self.watches.harvest(tid, CAP, &mut out) else { return };
        let sent =
            encode(port, seq, more, &out[..n], buf).is_some_and(|len| send(tid, &buf[..len]));
        if !sent {
            // Not delivered: what it carried goes back to pending and
            // nothing stays outstanding, so the next sweep tries again.
            let _ = self.watches.arm(tid, 0);
            if !self.retry.contains(&tid) {
                self.retry.push(tid);
            }
        }
    }
}
