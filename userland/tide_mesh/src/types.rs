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

//! The machine the code is typed on. It answers the hello with the
//! ciphertext, and in each round answers a commitment with its own, checks
//! the first once it is opened, and only then opens its own: it shows a
//! digit to no machine that has not proved that digit first. A wrong
//! digit, or any wrong message, ends the attempt, and the user starts
//! again with a new code.

use nsh_crypto::{encapsulate, Secret, EK_LEN};

use crate::code::{Code, DIGITS};
use crate::commit::{commit, nonce, proved, SHOWS, TYPES};
use crate::keys::{keys, Keys};
use crate::link::{Door, Seen};
use crate::pair::{Pair, Step};
use crate::waits::Waits;
use crate::wire::{message, read, COMMIT, HELLO, OPEN, REPLY};
use crate::MeshError;

/// Fresh random bytes for one attempt, used for nothing else.
pub struct TypesFresh {
    pub kem: [u8; 64],
    pub nonces: [u8; 32],
}

pub struct Types {
    door: Door,
    kem: Option<Secret<64>>,
    code: Code,
    nonces: Secret<32>,
    keys: Option<Keys>,
    round: u8,
    waits: Waits,
}

impl Types {
    /// A machine ready to pair under the code its user typed.
    pub fn new(code: Code, mut fresh: TypesFresh) -> Result<Types, MeshError> {
        if fresh.kem == [0; 64] || fresh.nonces == [0; 32] {
            return Err(MeshError::Key);
        }
        let kem = Some(Secret::take(&mut fresh.kem));
        let nonces = Secret::take(&mut fresh.nonces);
        let door = Door::default();
        Ok(Types { door, kem, code, nonces, keys: None, round: 0, waits: Waits::First })
    }

    /// Takes a message that came as `seen`. A packet the door refuses is
    /// not read and changes nothing; a wrong message ends the attempt.
    pub fn hear(&mut self, seen: &Seen, msg: &[u8]) -> Result<Step, MeshError> {
        self.door.admit(seen)?;
        let step = self.turn(msg);
        if step.is_err() {
            (self.waits, self.keys) = (Waits::Over, None);
        }
        step
    }

    fn turn(&mut self, msg: &[u8]) -> Result<Step, MeshError> {
        match self.waits {
            Waits::First => {
                let ek: [u8; EK_LEN] = read(msg, HELLO, 0)?;
                let fresh = self.kem.take().ok_or(MeshError::Order)?;
                let (ct, secret) = encapsulate(&ek, fresh).map_err(|_| MeshError::Key)?;
                self.keys = Some(keys(&secret, &ek, &ct)?);
                self.waits = Waits::Commit;
                Ok(Step { say: Some(message(REPLY, 0, &ct)), pair: None })
            }
            Waits::Commit => {
                self.waits = Waits::Open(read(msg, COMMIT, self.round)?);
                let key = &self.keys.as_ref().ok_or(MeshError::Order)?.commit;
                let mine = nonce(&self.nonces, self.round);
                let made = commit(key, TYPES, self.round, self.code.digit(self.round), &mine);
                Ok(Step { say: Some(message(COMMIT, self.round, &made)), pair: None })
            }
            Waits::Open(given) => {
                let key = &self.keys.as_ref().ok_or(MeshError::Order)?.commit;
                let digit = self.code.digit(self.round);
                proved(key, (SHOWS, self.round, digit), &read(msg, OPEN, self.round)?, &given)?;
                let say = Some(message(OPEN, self.round, &nonce(&self.nonces, self.round)));
                self.round += 1;
                if usize::from(self.round) < DIGITS {
                    self.waits = Waits::Commit;
                    return Ok(Step { say, pair: None });
                }
                self.waits = Waits::Over;
                let keys = self.keys.take().ok_or(MeshError::Order)?;
                let door = core::mem::take(&mut self.door);
                Ok(Step { say, pair: Some(Pair::new(keys, door, false)) })
            }
            Waits::Over => Err(MeshError::Order),
        }
    }
}
