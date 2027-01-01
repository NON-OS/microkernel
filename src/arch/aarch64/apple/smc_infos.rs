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

//! What the SMC says of a key: its size, type and flags, which come through
//! the shared buffer (macsmc.c at 201be96, `apple_smc_get_key_info`). Asked
//! once, after the first readings: of the key of the line that resets the
//! trackpad, which is not written, and of each key that gave no value. One
//! command is out at a time; the first that is not answered in time ends
//! it, as the keys polled wait meanwhile. Pure.

use super::smc::{key, Inbound, Smc, SmcError, INFO_LEN};
use super::smc_poll::COMMAND_NS;
use super::smc_rounds::KEYS;

/// The line that holds the trackpad of the M5 in reset (macOS 26.7.3,
/// 25G342).
pub const PAD_LINE: u32 = key(b"gP1c");

/// How the question about one key ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Asked {
    pub key: u32,
    /// The result of the SMC when it refused; else its words are in the
    /// shared buffer, until the next command.
    pub refused: Option<u8>,
}

pub struct Infos {
    keys: [Option<u32>; 1 + KEYS.len()],
    at: usize,
    /// The deadline of the command out.
    out: Option<u64>,
    ended: Option<Asked>,
}

pub enum Turn {
    Send(u64),
    Asked(Asked),
    Wait,
    Done,
}

impl Infos {
    /// Of `PAD_LINE` and of `silent`.
    pub fn of(silent: impl Iterator<Item = u32>) -> Self {
        let mut keys = [None; 1 + KEYS.len()];
        keys.iter_mut().zip([PAD_LINE].into_iter().chain(silent)).for_each(|(k, s)| *k = Some(s));
        Infos { keys, at: 0, out: None, ended: None }
    }

    pub fn turn(&mut self, smc: &mut Smc, now: u64) -> Result<Turn, SmcError> {
        if let Some(asked) = self.ended.take() {
            return Ok(Turn::Asked(asked));
        }
        if let Some(deadline) = self.out {
            if now < deadline {
                return Ok(Turn::Wait);
            }
            smc.timed_out();
            return Ok(Turn::Done);
        }
        let Some(key) = self.keys.get(self.at).copied().flatten() else { return Ok(Turn::Done) };
        let msg = smc.key_info(key)?;
        self.out = Some(now.saturating_add(COMMAND_NS));
        Ok(Turn::Send(msg))
    }

    /// One message of the endpoint; Some(word) is a notification.
    pub fn inbound(&mut self, smc: &mut Smc, msg: u64) -> Result<Option<u32>, SmcError> {
        let refused = match smc.inbound(msg) {
            Ok(Inbound::Notification(word)) => return Ok(Some(word)),
            Ok(Inbound::Answer { .. }) => None,
            Err(SmcError::Refused(r)) => Some(r),
            Ok(_) => return Ok(None),
            Err(e) => return Err(e),
        };
        if let Some(key) = self.keys.get(self.at).copied().flatten() {
            self.ended = Some(Asked { key, refused });
        }
        self.at += 1;
        self.out = None;
        Ok(None)
    }
}

/// What the SMC says of a key, as its bytes lie in the shared buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Info {
    pub size: u8,
    /// Four characters, first character highest.
    pub kind: u32,
    pub flags: u8,
}

impl Info {
    pub const fn from_bytes(b: [u8; INFO_LEN]) -> Self {
        Info { size: b[0], kind: u32::from_be_bytes([b[1], b[2], b[3], b[4]]), flags: b[5] }
    }
}
