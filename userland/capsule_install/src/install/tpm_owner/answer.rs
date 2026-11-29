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

//! The person's answer. Yes is the only path that passes the consent flag;
//! no leaves the TPM as it is.

use nonos_libc::{mk_tpm_owner_seal, TPM_OWNER_CONSENT};

/// What became of the question, for the done screen.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Owned {
    /// The owner and lockout authorisations are set.
    Sealed,
    /// The person said no.
    Declined,
    /// The kernel refused or stopped: its errno and the steps it did.
    Stopped { errno: i64, done: u64 },
}

pub fn answer(yes: bool) -> Owned {
    if !yes {
        return Owned::Declined;
    }
    match mk_tpm_owner_seal(TPM_OWNER_CONSENT) {
        (0, _) => Owned::Sealed,
        (errno, done) => Owned::Stopped { errno, done },
    }
}
