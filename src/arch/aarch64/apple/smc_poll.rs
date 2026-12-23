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

//! Reads a fixed set of SMC keys over the protocol of smc.rs, a part of them
//! each round: one command out at a time, each with `COMMAND_NS` to be
//! answered. A lost, refused or wrong-sized answer leaves that key not
//! known and the round goes on. Its caller sends what `next` gives, hands in
//! every message of the endpoint, and acts on the notifications handed back.
//! After `LOST_MAX` commands without any answer nothing more is sent until
//! the answer of the last one shows the SMC has caught up; until then every
//! round leaves its keys not known. Only `Key`s can be read. Pure.

use core::ops::Range;

use super::smc::{Inbound, Smc, SmcError};
use super::smc_keys::Key;
use super::smc_value::Value;

/// How long one command may take (Linux: SMC_TIMEOUT_MS 500,
/// drivers/mfd/macsmc.c in AsahiLinux/linux at 8488d50bbc52).
pub const COMMAND_NS: u64 = 500_000_000;
/// This many commands in a row without an answer and no more are sent. The
/// id of a command is four bits: past 16 a late answer would be taken for
/// that of another key.
pub const LOST_MAX: u8 = 8;

/// What `Poll::next` wants done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Send this message to the endpoint of the SMC.
    Send(u64),
    /// Nothing before a message or this time.
    Wait(u64),
    /// The round is over.
    Done,
}

pub struct Poll<const N: usize> {
    keys: [Key; N],
    /// What each gave when last asked for, None when it gave nothing.
    got: [Option<Value>; N],
    /// The key being read; `end` once the round is over.
    at: usize,
    end: usize,
    /// The deadline of the command out.
    out: Option<u64>,
    last_id: u64,
    lost: u8,
}

impl<const N: usize> Poll<N> {
    pub const fn new(keys: [Key; N]) -> Self {
        Poll { keys, got: [None; N], at: 0, end: 0, out: None, last_id: 0, lost: 0 }
    }

    /// Start a round of the keys at `part`, the others staying as read;
    /// false while one is under way.
    pub fn begin(&mut self, part: Range<usize>) -> bool {
        if self.at < self.end {
            return false;
        }
        (self.at, self.end) = (part.start, part.end.min(N));
        true
    }

    /// The value of `key` if the SMC gave one when last asked for it.
    pub fn got(&self, key: Key) -> Option<Value> {
        self.keys.iter().position(|&k| k == key).and_then(|i| self.got[i])
    }

    /// What to do now. An error is of `smc` itself: not ready, or busy with
    /// a command of another user; the round waits.
    pub fn next(&mut self, smc: &mut Smc, now: u64) -> Result<Step, SmcError> {
        if let Some(deadline) = self.out {
            if now < deadline {
                return Ok(Step::Wait(deadline));
            }
            smc.timed_out();
            self.out = None;
            self.lost = self.lost.saturating_add(1);
            self.keep(None);
        }
        while self.lost >= LOST_MAX && self.at < self.end {
            self.keep(None);
        }
        let Some(key) = self.keys[..self.end].get(self.at) else { return Ok(Step::Done) };
        let msg = smc.read_key(key.code(), key.kind().size())?;
        self.last_id = id(msg);
        self.out = Some(now.saturating_add(COMMAND_NS));
        Ok(Step::Send(msg))
    }

    /// One message of the endpoint. Some(word) is a notification
    /// (smc_events.rs); the round is where it was.
    pub fn inbound(&mut self, smc: &mut Smc, msg: u64) -> Result<Option<u32>, SmcError> {
        let answer = match smc.inbound(msg) {
            Ok(Inbound::Notification(word)) => return Ok(Some(word)),
            Ok(Inbound::Stray) => {
                if self.out.is_none() && id(msg) == self.last_id {
                    self.lost = 0;
                }
                return Ok(None);
            }
            Ok(Inbound::Ready { .. } | Inbound::Unplaced) => return Ok(None),
            Ok(Inbound::Answer { size, data }) => Some((size, data)),
            Err(SmcError::Refused(_)) => None,
            Err(e) => return Err(e),
        };
        if self.out.take().is_some() {
            self.lost = 0;
            let key = self.keys.get(self.at);
            self.keep(
                answer.zip(key).and_then(|((size, data), k)| k.kind().from_answer(size, data)),
            );
        }
        Ok(None)
    }

    /// The key at hand gave `value`; on to the next.
    fn keep(&mut self, value: Option<Value>) {
        if let Some(got) = self.got.get_mut(self.at) {
            *got = value;
            self.at += 1;
        }
    }
}

/// The id of a command or an answer.
const fn id(msg: u64) -> u64 {
    (msg >> 12) & 0xf
}
