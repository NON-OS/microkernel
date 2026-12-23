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

//! A TPM in the memory of a test: the NV indices, one policy session and the
//! hierarchy rules the floor leans on, at the level of command bytes. Its
//! signature check takes a signature of bytes that all equal `GOOD`. The
//! same sequences run on swtpm in userland/tpm_enroll_proofs.

use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

use super::scripted_nv::Index;
use crate::security::tpm_nv::policy_digest::{name_of, FLOOR_REF, PCR_SELECTION};

pub const GOOD: u8 = 0x77;
const REFUSED: u32 = 0x99D;
const SESSION: u32 = 0x0300_0000;

pub fn sha(parts: &[&[u8]]) -> [u8; 32] {
    let mut h = Sha256::new();
    parts.iter().for_each(|p| h.update(p));
    h.finalize().into()
}

/// The policy a session holds, and the state of the index it asks for.
#[derive(Default)]
pub struct Session {
    pub digest: [u8; 32],
    pub written: Option<bool>,
}

pub struct Tpm {
    pub nv: BTreeMap<u32, Index>,
    pub pcr4: [u8; 32],
    pub highest: u64,
    pub owner_empty: bool,
    /// Commands the TPM does not answer, by code; and what each command was.
    pub mute: Vec<u32>,
    pub sent: Vec<u32>,
    pub session: Session,
}

impl Tpm {
    pub fn new(pcr4: [u8; 32]) -> Self {
        let (nv, session) = (BTreeMap::new(), Session::default());
        Tpm { nv, pcr4, highest: 40, owner_empty: true, mute: vec![], sent: vec![], session }
    }

    pub fn submit(&mut self, cmd: &[u8], out: &mut [u8]) -> Option<usize> {
        let cc = u32::from_be_bytes(cmd[6..10].try_into().unwrap());
        self.sent.push(cc);
        if self.mute.contains(&cc) {
            return None;
        }
        let (rc, body) = self.run(cc, &cmd[10..]).map_or_else(|rc| (rc, vec![]), |b| (0, b));
        let mut r = vec![0x80, 0x01];
        r.extend_from_slice(&(10 + body.len() as u32).to_be_bytes());
        r.extend_from_slice(&rc.to_be_bytes());
        r.extend_from_slice(&body);
        out[..r.len()].copy_from_slice(&r);
        Some(r.len())
    }

    fn update(&mut self, cc: u32, parts: &[&[u8]]) -> Result<Vec<u8>, u32> {
        let (old, cc) = (self.session.digest, cc.to_be_bytes());
        self.session.digest = sha(&[&[&old[..], &cc], parts].concat());
        Ok(vec![])
    }

    fn run(&mut self, cc: u32, b: &[u8]) -> Result<Vec<u8>, u32> {
        let at = |i: usize| u32::from_be_bytes(b[i..i + 4].try_into().unwrap());
        match cc {
            0x176 => {
                self.session = Session::default();
                Ok(SESSION.to_be_bytes().to_vec())
            }
            0x165 => Ok(vec![]),
            0x16C => self.update(cc, &[&b[4..8]]),
            0x17F => self.update(cc, &[&PCR_SELECTION, &sha(&[&self.pcr4])]),
            0x18F => {
                self.session.written = Some(b[4] != 0);
                self.update(cc, &[&b[4..5]])
            }
            0x189 => Ok([&[0, 32][..], &self.session.digest].concat()),
            0x167 => {
                let public = &b[4..b.len() - 4];
                Ok([&[0x80, 0, 0, 1, 0, 34][..], &name_of(public)].concat())
            }
            0x177 if b[b.len() - 32..].iter().all(|&x| x == GOOD) => {
                Ok([&[0x80, 0x22, 0x40, 0, 0, 1, 0, 32][..], &b[6..38]].concat())
            }
            0x177 => Err(REFUSED),
            0x16A => self.authorize(b),
            _ => self.nv_command(cc, b, at(0)),
        }
    }

    /// PolicyAuthorize: the session holds what the ticket was made for.
    fn authorize(&mut self, b: &[u8]) -> Result<Vec<u8>, u32> {
        let (approved, name) = (&b[6..38], &b[42 + FLOOR_REF.len()..][..34]);
        if approved != self.session.digest || b[b.len() - 32..] != sha(&[approved, FLOOR_REF]) {
            return Err(REFUSED);
        }
        let first = sha(&[&[0; 32], &0x16Au32.to_be_bytes(), name]);
        self.session.digest = sha(&[&first, FLOOR_REF]);
        Ok(vec![])
    }
}
