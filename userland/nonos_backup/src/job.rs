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

//! The work the keyring does off its serving thread: make a file of the
//! words it holds, open a file once and compare what it holds with them, or
//! open one to restore the words in it. The words and the password are wiped when the job goes, whatever
//! way it ends.

use alloc::vec::Vec;

use nonos_lock::argon2::Params;
use nonos_lock::wipe::{ct_eq, secure_zero};

use crate::format::{Header, Refused, FINGERPRINT_LEN, MAX_WORDS_LEN, SALT_LEN};
use crate::phrase::Phrase;

pub enum Job {
    Seal {
        words: Vec<u8>,
        password: Vec<u8>,
        salt: [u8; SALT_LEN],
        fingerprint: [u8; FINGERPRINT_LEN],
        day: u32,
    },
    Check {
        file: Vec<u8>,
        password: Vec<u8>,
        words: Vec<u8>,
    },
    /// Open a file for the words in it.
    Open {
        file: Vec<u8>,
        password: Vec<u8>,
    },
}

impl Drop for Job {
    fn drop(&mut self) {
        match self {
            Job::Seal { words, password, salt, .. } => {
                secure_zero(words);
                secure_zero(password);
                secure_zero(salt);
            }
            Job::Check { password, words, .. } => {
                secure_zero(words);
                secure_zero(password);
            }
            Job::Open { password, .. } => secure_zero(password),
        }
    }
}

/// The wallet a file holds: its first 0x address, the day the file was
/// saved (0 not known), and whether its words carry the LONEWOLF tag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offer {
    pub address: [u8; 20],
    pub day: u32,
    pub tagged: bool,
}

/// What a job came to, as the wire carries it: a file made, or a check.
#[derive(Debug, PartialEq, Eq)]
pub enum Done {
    File(Vec<u8>),
    /// The file opens with the password and holds these words.
    Same,
    /// It opens, and holds other words than the wallet's.
    Other,
    Refused(Refused),
    /// The file could not be made: no memory for the key, or words too long.
    Failed,
    /// What a file opened to be restored holds, and the day it was saved.
    /// It stays in the keyring: on the wire it is `Failed`.
    Words(Phrase, u32),
    /// Whose words those are, as the wallet is told.
    Offer(Offer),
}

impl Done {
    /// One byte for the wire, then the file when there is one.
    pub fn code(&self) -> u8 {
        match self {
            Done::File(_) => 0,
            Done::Same => 1,
            Done::Other => 2,
            Done::Refused(Refused::NotABackup) => 3,
            Done::Refused(Refused::Version) => 4,
            Done::Refused(Refused::Damaged) => 5,
            Done::Refused(Refused::Locked) => 6,
            Done::Failed | Done::Words(..) => 7,
            Done::Offer(_) => 8,
        }
    }
}

/// Do `job` at `params` (a save's cost; a check reads the file's own).
pub fn run(job: Job, params: Params, between: &mut dyn FnMut()) -> Done {
    match &job {
        Job::Seal { words, password, salt, fingerprint, day } => {
            match crate::seal(words, password, salt, (fingerprint, *day), params, between) {
                Some(file) => Done::File(file),
                None => Done::Failed,
            }
        }
        Job::Check { file, password, words } => {
            let mut out = [0u8; MAX_WORDS_LEN];
            let done = match crate::open(file, password, &mut out, between) {
                Ok(n) if n == words.len() && ct_eq(&out[..n], words) => Done::Same,
                Ok(_) => Done::Other,
                Err(r) => Done::Refused(r),
            };
            secure_zero(&mut out);
            done
        }
        Job::Open { file, password } => {
            let mut out = [0u8; MAX_WORDS_LEN];
            /* A file whose words are no phrase was not made by a wallet. */
            let done = match crate::open(file, password, &mut out, between) {
                Ok(n) => match (Phrase::read(&out[..n]), Header::parse(file)) {
                    (Some(p), Ok(h)) => Done::Words(p, h.day),
                    _ => Done::Refused(Refused::Damaged),
                },
                Err(r) => Done::Refused(r),
            };
            secure_zero(&mut out);
            done
        }
    }
}

/// How long a finished job is kept for the program that started it.
pub const KEPT_MS: i64 = 300_000;

/// Whether a finished job is dropped and wiped rather than kept: the
/// program that started it ended, as a restarted wallet's did, or it was
/// not taken in KEPT_MS. A job still running is never dropped here.
pub fn left(finished_ms: i64, now_ms: i64, owner_alive: bool) -> bool {
    !owner_alive || now_ms.saturating_sub(finished_ms) >= KEPT_MS
}

/// The words of `indices` as the file holds them: lower case, one space
/// between, as LONEWOLF and every BIP39 wallet type them.
pub fn text(indices: &[u16]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    out.try_reserve_exact(MAX_WORDS_LEN).ok()?;
    for (i, w) in indices.iter().enumerate() {
        let word = nonos_hd::ENGLISH_WORDLIST.get(usize::from(*w))?;
        if i > 0 {
            out.push(b' ');
        }
        out.extend_from_slice(word.as_bytes());
    }
    (out.len() <= MAX_WORDS_LEN).then_some(out)
}
