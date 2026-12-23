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

//! The credential the operator made with `nsh-enrol credential`, answered by
//! this TPM. The operator puts `credential.blob` and `credential.secret`
//! under /nonos/nsh; they are activated against the EK of the TPM for its
//! AK, and what the TPM gives back is written beside them as
//! `credential.answer`, which `nsh-enrol body` takes with
//! `credential.expect`. A pair is activated once a boot, and again when
//! either file changes; one the TPM refuses is not tried again until then.

use alloc::vec::Vec;

/// What the operator puts on the machine, from `nsh-enrol credential`.
pub const BLOB_PATH: &[u8] = b"/nonos/nsh/credential.blob";
pub const SECRET_PATH: &[u8] = b"/nonos/nsh/credential.secret";
/// What the machine gives back: the credential, as the TPM recovered it.
pub const ANSWER_PATH: &[u8] = b"/nonos/nsh/credential.answer";
/// The longest file read: the largest encrypted secret the kernel frames.
pub const FILE_MAX: usize = 512;

const WAKE_MS: u64 = 1_000;
const LOOK_MS: u64 = 5_000;
const FOREVER: u64 = 0;

/// What one look at the pair did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// No pair, or the one already answered this boot.
    Waiting,
    /// Activated, and the answer kept.
    Answered,
    /// Activated, but the store did not keep the answer: looked at again.
    Unkept,
    /// The TPM did not activate it, with this errno.
    Refused(i64),
}

/// The pair last activated this boot, and whether the machine is enrolled
/// for its host keys, after which nothing is looked for.
pub struct Credential {
    last: Option<[u8; 32]>,
    pub enrolled: bool,
}

impl Default for Credential {
    fn default() -> Self {
        Self::new()
    }
}

impl Credential {
    pub const fn new() -> Self {
        Credential { last: None, enrolled: false }
    }

    /// How long the service loop may wait for a call: a second while the
    /// keys are not settled, five while a credential may still come, and
    /// without end once the machine is enrolled.
    pub fn wait(&self, settled: bool) -> u64 {
        match (settled, self.enrolled) {
            (false, _) => WAKE_MS,
            (true, false) => LOOK_MS,
            (true, true) => FOREVER,
        }
    }

    /// One look: `files` is the blob and the secret when both were read.
    pub fn step(
        &mut self,
        files: Option<(Vec<u8>, Vec<u8>)>,
        activate: impl FnOnce(&[u8], &[u8]) -> Result<Vec<u8>, i64>,
        keep: impl FnOnce(&[u8]) -> bool,
    ) -> Step {
        let Some((blob, secret)) = files.filter(|_| !self.enrolled) else { return Step::Waiting };
        let seen = nonos_hash::sha256(&[&blob[..], &secret[..]].concat());
        if self.last == Some(seen) {
            return Step::Waiting;
        }
        self.last = Some(seen);
        match activate(&blob, &secret) {
            Ok(answer) if keep(&answer) => Step::Answered,
            Ok(_) => {
                self.last = None;
                Step::Unkept
            }
            Err(rc) => Step::Refused(rc),
        }
    }
}
