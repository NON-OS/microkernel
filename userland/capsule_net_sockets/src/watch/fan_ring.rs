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

//! Ringing the waiters a turn found due, and those a full inbox left owed.

use super::super::doorbell::encode;
use super::super::table::Ready;
use super::{Fan, Sent};

impl<const CAP: usize> Fan<CAP> {
    /// Ring each waiter in `due`, and each owed a retry. `buf` holds one
    /// doorbell; `send` says whether it was delivered.
    pub fn ring(
        &mut self,
        due: &[u32],
        port: u32,
        buf: &mut [u8],
        mut send: impl FnMut(u32, &[u8]) -> Sent,
    ) {
        let mut all = core::mem::take(&mut self.retry);
        for tid in due {
            if !all.contains(tid) {
                all.push(*tid);
            }
        }
        for tid in all {
            let mut out = [Ready { token: 0, bits: 0 }; CAP];
            let Some((seq, n, more)) = self.watches.harvest(tid, CAP, &mut out) else { continue };
            let sent = match encode(port, seq, more, &out[..n], buf) {
                Some(len) => send(tid, &buf[..len]),
                None => Sent::Busy,
            };
            match sent {
                Sent::Delivered => {}
                // Back to pending, nothing outstanding, tried next turn.
                Sent::Busy => {
                    let _ = self.watches.arm(tid, 0);
                    if !self.retry.contains(&tid) {
                        self.retry.push(tid);
                    }
                }
                Sent::Gone => self.watches.forget_waiter(tid),
            }
        }
    }
}
