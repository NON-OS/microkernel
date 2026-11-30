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

//! Whether to ask at all: the TPM answers STATE, the floor pair is the
//! loader's, and neither authorisation is set. Anything else, no TPM
//! included, leaves the TPM as it is and the question unasked.

use nonos_libc::{mk_tpm_owner_state, TPM_FLOOR_PAIR_OURS, TPM_LOCKOUT_AUTH_SET, TPM_OWNER_AUTH_SET};

pub fn offered() -> bool {
    let word = mk_tpm_owner_state();
    if word < 0 {
        return false;
    }
    let word = word as u64;
    word & TPM_FLOOR_PAIR_OURS != 0 && word & (TPM_OWNER_AUTH_SET | TPM_LOCKOUT_AUTH_SET) == 0
}
