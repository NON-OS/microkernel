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

//! The commands of the HID transport (dchid_start.rs): queued, sent one at a
//! time, and each answered or timed out before the next.

use super::dchid_frame::{encode_cmd, sub_header, Packet, CHANNEL_CMD};
use super::dchid_start::Start;
use super::dchid_start_types::*;

impl Start {
    pub(super) fn push(
        &mut self,
        iface: u8,
        flags: u8,
        msg: &[u8],
        then: Then,
    ) -> Result<(), StartError> {
        let mut bytes = [0u8; CMD_MAX];
        bytes.get_mut(..msg.len()).ok_or(StartError::TooLong)?.copy_from_slice(msg);
        let slot = self.queue.get_mut(self.queued).ok_or(StartError::Full)?;
        *slot = Some(Cmd { iface, flags, bytes, len: msg.len(), then });
        self.queued += 1;
        Ok(())
    }

    pub(super) fn enable(&mut self, i: u8) -> Result<(), StartError> {
        self.push(0, COMM_FLAGS, &[CMD_ENABLE_INTERFACE, i], Then::Enabled(i))?;
        if let Some(f) = self.ifaces[usize::from(i)].as_mut() {
            f.phase = Phase::Enabling;
        }
        Ok(())
    }

    /// Queue a command of a driver: `msg`, its report ID or command first,
    /// under `flags` to `iface`, below 16. How it ended is `answered`.
    pub fn send(&mut self, iface: u8, flags: u8, msg: &[u8]) -> Result<(), StartError> {
        self.answer = None;
        self.push(iface, flags, msg, Then::Kept)
    }

    /// How the last command given to `send` ended, once it has; said once.
    pub fn answered(&mut self) -> Option<Answer> {
        self.answer.take()
    }

    /// Nothing is out and nothing is queued.
    pub fn idle(&self) -> bool {
        self.outstanding.is_none() && self.queued == 0
    }

    /// The packet of the next command in `out`, if none is waiting for its
    /// answer and one is queued; how long it is.
    pub fn next_command(&mut self, out: &mut [u8]) -> Option<usize> {
        if self.outstanding.is_some() || self.queued == 0 {
            return None;
        }
        let c = self.queue[0]?;
        let seq = *self.seq.get(usize::from(c.iface))?;
        let n = encode_cmd(seq, c.iface, c.flags, &c.bytes[..c.len], out)?;
        self.queue.copy_within(1..self.queued, 0);
        self.queued -= 1;
        self.queue[self.queued] = None;
        self.outstanding = Some(c);
        Some(n)
    }

    /// A packet on the command channel: the answer to the outstanding
    /// command when its interface, sequence, flags and first byte are those of
    /// that command, with the return code it carries. Anything else changes
    /// nothing.
    pub fn reply(&mut self, p: Packet<'_>) -> Option<u32> {
        let c = self.outstanding?;
        let (flags, data, retcode) = sub_header(p.body)?;
        let matches = p.channel == CHANNEL_CMD
            && p.iface == c.iface
            && Some(&p.seq) == self.seq.get(usize::from(c.iface))
            && flags == c.flags
            && data.first() == Some(&c.bytes[0]);
        if !matches {
            return None;
        }
        self.finish(retcode == 0, data);
        Some(retcode)
    }

    /// A command is out and not yet answered.
    pub fn waiting(&self) -> bool {
        self.outstanding.is_some()
    }

    /// The outstanding command had no answer in time: it failed.
    pub fn timed_out(&mut self) {
        if let Some(c) = self.outstanding {
            if let Then::Enabled(i) = c.then {
                self.unanswered |= 1 << i;
            }
            self.finish(false, &[]);
        }
    }

    fn finish(&mut self, ok: bool, data: &[u8]) {
        let Some(c) = self.outstanding.take() else { return };
        match c.then {
            Then::Nothing => {}
            Then::Enabled(i) => {
                // One that said it is ready before this answer stays so.
                let f = self.ifaces[usize::from(i)].as_mut();
                if let Some(f) = f.filter(|f| f.phase == Phase::Enabling) {
                    f.phase = if ok { Phase::Enabled } else { Phase::Failed };
                }
            }
            Then::Kept => self.answer = Some(Answer::new(ok, data)),
        }
        if let Some(seq) = self.seq.get_mut(usize::from(c.iface)) {
            *seq = seq.wrapping_add(1);
        }
    }
}
