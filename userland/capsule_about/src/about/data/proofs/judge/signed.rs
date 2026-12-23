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

//! What asking the TPM for a signed document came to.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

/// A document this window checked whole: the signature of the TPM, the
/// challenge it was sent, the values under the quote and the programs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checked {
    /// The BLAKE3 root over every registry entry, as signed.
    pub registry: [u8; 32],
    pub entries: u32,
    pub pcr8: [u8; 32],
    pub pcr9: [u8; 32],
    /// Every firmware event replayed to the signed values. False when the
    /// machine sent an empty log, which settles nothing about the firmware.
    pub log: bool,
    pub unit: Option<&'static str>,
    pub dma_held: bool,
    pub unconfined: u32,
    pub open_devices: u32,
    /// The time of asking, as text and in milliseconds since the kernel
    /// started.
    pub asked: String,
    pub at_ms: Option<u64>,
    pub quote: Vec<u8>,
    pub signature: Vec<u8>,
    pub key: [u8; 64],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Signed {
    /// Nothing was asked yet.
    NotAsked,
    /// The kernel gave no random bytes to make a challenge of.
    NoChallenge,
    /// The kernel answers a few of these a second and this one came too soon.
    Paced,
    /// The kernel gave no document and, by design, no reason.
    Refused,
    /// What came back is not a document this window reads.
    Malformed,
    /// A program started or left while the TPM was signing.
    Changed,
    /// A check on the document failed, by the name of the check.
    Failed(&'static str),
    Checked(Box<Checked>),
}

/// A document this old no longer speaks for the present, whatever it says.
pub const LAPSES_MS: u64 = 300_000;
/// It is asked for again a minute before that.
const RENEW_MS: u64 = 240_000;
/// Between an answer and the next question the window asks by itself.
pub const PAUSE_MS: u64 = 1_000;
/// The same after an answer that will not change by asking at once.
const LONG_PAUSE_MS: u64 = 10_000;

impl Signed {
    /// Whether this answer settles something, for good or bad.
    fn settles(&self) -> bool {
        match self {
            Signed::Checked(_) | Signed::Failed(_) | Signed::Malformed => true,
            Signed::NotAsked
            | Signed::NoChallenge
            | Signed::Paced
            | Signed::Refused
            | Signed::Changed => false,
        }
    }

    /// What the window holds after `answer`: one that settles nothing takes
    /// the place of no document and hides no failure.
    pub fn after(self, answer: Signed) -> Signed {
        match self.settles() && !answer.settles() {
            true => self,
            false => answer,
        }
    }

    /// Whether the document covers the list `registry` and is young enough
    /// at `now` to speak for the machine.
    pub fn current(&self, registry: Option<[u8; 32]>, now: Option<u64>) -> bool {
        let Signed::Checked(c) = self else { return false };
        registry == Some(c.registry) && c.age(now).is_some_and(|age| age < LAPSES_MS)
    }

    /// Whether the window asks again by itself at `now`, when the last answer
    /// came at `answered`: the document it holds is over another list or
    /// getting old, or the TPM was asked at the wrong moment.
    pub fn due(
        &self,
        registry: Option<[u8; 32]>,
        now: Option<u64>,
        (answered, settled): (u64, bool),
    ) -> bool {
        let Some(at) = now else { return false };
        let pause = if settled { PAUSE_MS } else { LONG_PAUSE_MS };
        if at.saturating_sub(answered) < pause {
            return false;
        }
        match self {
            Signed::Checked(c) => {
                !self.current(registry, now) || c.age(now).is_none_or(|age| age >= RENEW_MS)
            }
            Signed::NotAsked | Signed::Paced | Signed::Changed => true,
            Signed::NoChallenge | Signed::Refused | Signed::Failed(_) | Signed::Malformed => false,
        }
    }
}

impl Checked {
    fn age(&self, now: Option<u64>) -> Option<u64> {
        now?.checked_sub(self.at_ms?)
    }
}
