// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The approvals a test release signs, and the floor sequences of the loader
//! run over the TPM of scripted_tpm.rs.

use crate::scripted_tpm::{Tpm, GOOD};
use crate::security::tpm_nv::approvals::{Approvals, MAGIC};
use crate::security::tpm_nv::authorize::Policy;
use crate::security::tpm_nv::floor_seq::raise_with;
use crate::security::tpm_nv::pair::{Pair, BOOT};
use crate::security::tpm_nv::pair_read::{pair_read_with, PairRead};
use crate::security::tpm_nv::policy_digest::approved;
use crate::security::tpm_nv::start::start_policy;

pub const HERE: [u8; 32] = [4; 32];
pub const ELSEWHERE: [u8; 32] = [5; 32];

pub fn entries(list: &[(u32, [u8; 32])]) -> Policy {
    let mut file = MAGIC.to_vec();
    for (cc, digest) in list {
        file.extend([&cc.to_be_bytes()[..], digest, &[GOOD; 64]].concat());
    }
    let approvals = Approvals::parse(&file).unwrap();
    Policy { key_x: [1; 32], key_y: [2; 32], approvals }
}

pub fn covering(pcr4: [u8; 32]) -> Policy {
    entries(&WRITES.map(|cc| (cc, approved(cc, &pcr4))))
}

pub const WRITES: [u32; 3] = [0x134, 0x137, 0x138];

/// The approvals that start a floor on any path, and raise none.
pub fn start() -> Policy {
    entries(&WRITES.map(|cc| (cc, start_policy(cc, cc == 0x138).unwrap())))
}

pub fn read(t: &mut Tpm, p: &Policy) -> PairRead {
    read_kept(t, p, false)
}

/// `kept`: the shadow of the data volume says a floor above 0 ran here.
pub fn read_kept(t: &mut Tpm, p: &Policy, kept: bool) -> PairRead {
    pair_read_with(|c: &[u8], r: &mut [u8]| t.submit(c, r), p, Pair { kept, ..BOOT })
}

pub fn raise(t: &mut Tpm, p: &Policy, to: u64) -> bool {
    raise_with(|c: &[u8], r: &mut [u8]| t.submit(c, r), p, to)
}
