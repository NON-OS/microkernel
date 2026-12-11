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

//! The commands of the HID transport to interface 0 (dchid_start.rs): queued,
//! sent one at a time, and each answered or timed out before the next.

use super::dchid_frame::{encode_cmd, sub_header, Packet, CHANNEL_CMD};
use super::dchid_start::Start;
use super::dchid_start_types::*;

impl Start {
    pub(super) fn push(&mut self, msg: &[u8], enables: Option<u8>) -> Result<(), StartError> {
        let mut bytes = [0u8; CMD_MAX];
        bytes.get_mut(..msg.len()).ok_or(StartError::TooLong)?.copy_from_slice(msg);
        let slot = self.queue.get_mut(self.queued).ok_or(StartError::Full)?;
        *slot = Some(Cmd { bytes, len: msg.len(), enables });
        self.queued += 1;
        Ok(())
    }

    pub(super) fn enable(&mut self, i: u8) -> Result<(), StartError> {
        if let Some(f) = self.ifaces[usize::from(i)].as_mut() {
            f.phase = Phase::Enabling;
        }
        self.push(&[CMD_ENABLE_INTERFACE, i], Some(i))
    }

    /// The packet of the next command in `out`, if none is waiting for its
    /// answer and one is queued; how long it is.
    pub fn next_command(&mut self, out: &mut [u8]) -> Option<usize> {
        if self.outstanding.is_some() || self.queued == 0 {
            return None;
        }
        let c = self.queue[0]?;
        let n = encode_cmd(self.seq, 0, COMM_FLAGS, &c.bytes[..c.len], out)?;
        self.queue.copy_within(1..self.queued, 0);
        self.queued -= 1;
        self.queue[self.queued] = None;
        self.outstanding = Some(c);
        Some(n)
    }

    /// A packet on the command channel: the answer to the outstanding
    /// command when its sequence, flags and first byte are those of that command,
    /// with the return code it carries. Anything else changes nothing.
    pub fn reply(&mut self, p: Packet<'_>) -> Option<u32> {
        let c = self.outstanding?;
        let (flags, data, retcode) = sub_header(p.body)?;
        let matches = p.channel == CHANNEL_CMD
            && p.iface == 0
            && p.seq == self.seq
            && flags == COMM_FLAGS
            && data.first() == Some(&c.bytes[0]);
        if !matches {
            return None;
        }
        self.finish(retcode == 0);
        Some(retcode)
    }

    /// A command is out and not yet answered.
    pub fn waiting(&self) -> bool {
        self.outstanding.is_some()
    }

    /// The outstanding command had no answer in time: it failed.
    pub fn timed_out(&mut self) {
        if self.outstanding.is_some() {
            self.finish(false);
        }
    }

    fn finish(&mut self, ok: bool) {
        if let Some(i) = self.outstanding.take().and_then(|c| c.enables) {
            if let Some(f) = self.ifaces[usize::from(i)].as_mut() {
                f.phase = if ok { Phase::Enabled } else { Phase::Failed };
            }
        }
        self.seq = self.seq.wrapping_add(1);
    }
}
