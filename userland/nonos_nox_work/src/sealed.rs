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

//! Hidden tests sealed to the drawn jurors (NoxProofBounty, sealed tests):
//! the operator setSealKey and the poster seal calls, and the Sealed log
//! a juror reads to find its own wrap. The log is read strictly: every
//! offset where abi.encode puts it, every wrap 0 or WRAP_LEN bytes, every
//! pad zero, nothing after.

use alloc::vec::Vec;

use crate::abi::{encode, Arg};

pub const SET_SEAL_KEY: [u8; 4] = [0x1b, 0x6e, 0xf1, 0x67];
pub const SEAL: [u8; 4] = [0x58, 0xdf, 0x6d, 0x38];
/// keccak256("Sealed(bytes32,bytes32,bytes32[5],bytes32[5],bytes[5])").
pub const SEALED_TOPIC: [u8; 32] = [
    0x88, 0xc3, 0x9e, 0x6c, 0x14, 0x84, 0x36, 0x57, 0x71, 0x6c, 0x64, 0xba, 0xae, 0x0e, 0x66, 0xab,
    0x8a, 0x52, 0xe4, 0x11, 0x0c, 0xe0, 0x9d, 0x40, 0x19, 0xe6, 0x56, 0xf1, 0x54, 0x85, 0xf2, 0x41,
];
/// NoxProofBounty.WRAP_LEN, nonos_nox_chunks::WRAP_LEN.
pub const WRAP_LEN: usize = 80;
const SEATS: usize = 5;

/// setSealKey(machineId, key): the operator publishes its X25519 key.
pub fn set_seal_key(machine_id: &[u8; 32], key: &[u8; 32]) -> Vec<u8> {
    encode(SET_SEAL_KEY, &[Arg::Word(*machine_id), Arg::Word(*key)])
}

/// seal(bountyId, panelId, bytes[5] wraps): the five wraps of the poster.
pub fn seal(bounty_id: &[u8; 32], panel_id: &[u8; 32], wraps: &[&[u8]; SEATS]) -> Vec<u8> {
    encode(SEAL, &[Arg::Word(*bounty_id), Arg::Word(*panel_id), Arg::BytesN(wraps)])
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Sealed {
    pub bounty_id: [u8; 32],
    pub panel_id: [u8; 32],
    pub jurors: [[u8; 32]; SEATS],
    pub keys: [[u8; 32]; SEATS],
    pub wraps: [Vec<u8>; SEATS],
}

impl Sealed {
    /// The wrap sealed to `machine_id` seat, if it sits on this panel and
    /// was sealed to.
    pub fn wrap_for(&self, machine_id: &[u8; 32]) -> Option<&[u8]> {
        let seat = self.jurors.iter().position(|j| j == machine_id)?;
        let w = self.wraps.get(seat)?;
        (!w.is_empty()).then_some(w.as_slice())
    }

    /// A Sealed log: topics [SEALED_TOPIC, bountyId, panelId], data
    /// abi.encode(jurors, keys, wraps).
    pub fn from_log(topics: &[[u8; 32]], data: &[u8]) -> Option<Sealed> {
        let [topic, bounty_id, panel_id] = topics else { return None };
        (*topic == SEALED_TOPIC).then_some(())?;
        let (head, block) = data.split_at_checked(32 * (2 * SEATS + 1))?;
        let words: Vec<[u8; 32]> =
            head.chunks(32).map(|c| c.try_into().ok()).collect::<Option<_>>()?;
        let (jurors, rest) = words.split_at(SEATS);
        let (keys, offset) = rest.split_at(SEATS);
        (num(offset.first()?)? == head.len()).then_some(())?;
        Some(Sealed {
            bounty_id: *bounty_id,
            panel_id: *panel_id,
            jurors: jurors.try_into().ok()?,
            keys: keys.try_into().ok()?,
            wraps: wraps(block)?,
        })
    }
}

/// bytes[5], each 0 or WRAP_LEN bytes, laid out exactly as abi.encode lays
/// it, so one log has one reading.
fn wraps(block: &[u8]) -> Option<[Vec<u8>; SEATS]> {
    let mut out: [Vec<u8>; SEATS] = Default::default();
    let mut at = 32 * SEATS;
    for (i, slot) in out.iter_mut().enumerate() {
        let off = num(block.get(32 * i..32 * i + 32)?.try_into().ok()?)?;
        (off == at).then_some(())?;
        let len = num(block.get(at..at + 32)?.try_into().ok()?)?;
        (len == 0 || len == WRAP_LEN).then_some(())?;
        let padded = len.next_multiple_of(32);
        let body = block.get(at + 32..at + 32 + padded)?;
        body.get(len..)?.iter().all(|b| *b == 0).then_some(())?;
        *slot = body.get(..len)?.to_vec();
        at += 32 + padded;
    }
    (block.len() == at).then_some(out)
}

/// A word that holds a small number, or none.
fn num(w: &[u8; 32]) -> Option<usize> {
    w[..24].iter().all(|b| *b == 0).then_some(())?;
    usize::try_from(u64::from_be_bytes(w[24..].try_into().ok()?)).ok()
}
