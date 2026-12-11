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

//! The machine that shows the code. It sends its encapsulation key, takes
//! the ciphertext, and then proves the code one digit a round: it commits
//! to the digit, takes the commitment of the other machine, opens its own,
//! and checks the one it was given once that is opened. It opens first,
//! so a machine that does not know the code learns one digit and must
//! have committed to it already: it is found out in that same round.
//! Eight rounds leave a stranger one chance in ten million. A code is
//! good for one attempt: any wrong message ends this machine.

use alloc::vec::Vec;

use nsh_crypto::{ClientKem, Secret, CT_LEN};

use crate::code::{Code, DIGITS};
use crate::commit::{commit, nonce, proved, SHOWS, TYPES};
use crate::keys::{keys, Keys};
use crate::link::{Door, Seen};
use crate::pair::{Pair, Step};
use crate::waits::Waits;
use crate::wire::{message, read, COMMIT, HELLO, OPEN, REPLY};
use crate::MeshError;

/// Fresh random bytes for one attempt, used for nothing else.
pub struct ShowsFresh {
    pub kem: [u8; 32],
    pub code: [u8; 32],
    pub nonces: [u8; 32],
}

pub struct Shows {
    door: Door,
    kem: Option<ClientKem>,
    ek: Vec<u8>,
    code: Code,
    nonces: Secret<32>,
    keys: Option<Keys>,
    round: u8,
    waits: Waits,
}

impl Shows {
    /// A machine ready to pair, and the hello it sends.
    pub fn new(mut fresh: ShowsFresh) -> Result<(Shows, Vec<u8>), MeshError> {
        if fresh.kem == [0; 32] || fresh.nonces == [0; 32] {
            return Err(MeshError::Key);
        }
        let code = Code::fresh(&fresh.code)?;
        let (kem, ek) = ClientKem::new(Secret::take(&mut fresh.kem));
        let (kem, ek, nonces) = (Some(kem), ek.to_vec(), Secret::take(&mut fresh.nonces));
        let hello = message(HELLO, 0, &ek);
        let (door, keys, round, waits) = (Door::default(), None, 0, Waits::First);
        Ok((Shows { door, kem, ek, code, nonces, keys, round, waits }, hello))
    }

    /// The code to show on the console.
    pub fn code(&self) -> &Code {
        &self.code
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
                let ct: [u8; CT_LEN] = read(msg, REPLY, 0)?;
                let secret = self.kem.take().ok_or(MeshError::Order)?.decapsulate(&ct);
                self.keys = Some(keys(&secret, &self.ek, &ct)?);
                self.commits()
            }
            Waits::Commit => {
                self.waits = Waits::Open(read(msg, COMMIT, self.round)?);
                let open = message(OPEN, self.round, &nonce(&self.nonces, self.round));
                Ok(Step { say: Some(open), pair: None })
            }
            Waits::Open(given) => {
                let key = &self.keys.as_ref().ok_or(MeshError::Order)?.commit;
                let digit = self.code.digit(self.round);
                proved(key, (TYPES, self.round, digit), &read(msg, OPEN, self.round)?, &given)?;
                self.round += 1;
                if usize::from(self.round) < DIGITS {
                    return self.commits();
                }
                self.waits = Waits::Over;
                let keys = self.keys.take().ok_or(MeshError::Order)?;
                let door = core::mem::take(&mut self.door);
                Ok(Step { say: None, pair: Some(Pair::new(keys, door, true)) })
            }
            Waits::Over => Err(MeshError::Order),
        }
    }

    /// The commitment to the digit of this round.
    fn commits(&mut self) -> Result<Step, MeshError> {
        let key = &self.keys.as_ref().ok_or(MeshError::Order)?.commit;
        let mine = nonce(&self.nonces, self.round);
        let made = commit(key, SHOWS, self.round, self.code.digit(self.round), &mine);
        self.waits = Waits::Commit;
        Ok(Step { say: Some(message(COMMIT, self.round, &made)), pair: None })
    }
}
