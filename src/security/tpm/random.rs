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

//! `TPM2_GetRandom` (TPM 2.0 Part 3, 16.1): 32 bytes from the TPM
//! generator, asked for when a boot has no CPU random instruction and no
//! firmware seed (crypto::util::rng::entropy::boot_rule). A response that is
//! not exactly 32 bytes is refused, not used short.

use super::machine_key::consts::{HEADER_LEN, TPM_ST_NO_SESSIONS};
use super::machine_key::run::run;
use super::machine_key::wire::{checked, digest_at, frame};
use super::machine_key::KeyError;

const TPM_CC_GET_RANDOM: u32 = 0x0000_017B;
const BYTES: u16 = 32;

pub fn get_random() -> Result<[u8; 32], KeyError> {
    let resp = run(&frame(TPM_ST_NO_SESSIONS, TPM_CC_GET_RANDOM, &BYTES.to_be_bytes()))?;
    digest_at(checked(&resp)?, HEADER_LEN)
}
