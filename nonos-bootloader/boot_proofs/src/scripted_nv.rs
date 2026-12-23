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

//! PolicyAuthorize and the NV commands of the TPM of scripted_tpm.rs. A write holds the session
//! to the authPolicy of the index and to PolicyNvWritten; a counter starts
//! above every counter there ever was.

use super::scripted_tpm::{sha, Tpm, REFUSED};
use crate::security::tpm_nv::pair::*;
use crate::security::tpm_nv::policy_digest::{name_of, FLOOR_REF};

const HANDLE: u32 = 0x18B;
const UNINITIALIZED: u32 = 0x14A;

#[derive(Clone)]
pub struct Index {
    pub public: Vec<u8>,
    pub value: u64,
}

impl Index {
    pub fn attributes(&self) -> u32 {
        u32::from_be_bytes(self.public[6..10].try_into().unwrap())
    }
    pub fn set(&mut self, bits: u32) {
        let a = self.attributes() | bits;
        self.public[6..10].copy_from_slice(&a.to_be_bytes());
    }
}

impl Tpm {
    /// PolicyAuthorize: the session holds what the ticket was made for.
    pub fn authorize(&mut self, b: &[u8]) -> Result<Vec<u8>, u32> {
        let (approved, name) = (&b[6..38], &b[42 + FLOOR_REF.len()..][..34]);
        if approved != self.session.digest || b[b.len() - 32..] != sha(&[approved, FLOOR_REF]) {
            return Err(REFUSED);
        }
        let first = sha(&[&[0; 32], &0x16Au32.to_be_bytes(), name]);
        self.session.digest = sha(&[&first, FLOOR_REF]);
        Ok(vec![])
    }

    pub fn nv_command(&mut self, cc: u32, b: &[u8], index: u32) -> Result<Vec<u8>, u32> {
        if cc == 0x12A {
            return self.define(b);
        }
        let ix = self.nv.get(&index).cloned().ok_or(HANDLE)?;
        match cc {
            0x169 => {
                let len = (ix.public.len() as u16).to_be_bytes();
                Ok([&len[..], &ix.public, &[0, 34], &name_of(&ix.public)].concat())
            }
            0x14E if ix.attributes() & WRITTEN == 0 => Err(UNINITIALIZED),
            0x14E => Ok([&[0, 0, 0, 10, 0, 8][..], &ix.value.to_be_bytes()].concat()),
            0x134 | 0x137 | 0x138 => self.write(cc, b, index, ix),
            _ => panic!("command {cc:#x}"),
        }
    }

    fn define(&mut self, b: &[u8]) -> Result<Vec<u8>, u32> {
        let public = b[21..].to_vec();
        let index = u32::from_be_bytes(public[..4].try_into().unwrap());
        if !self.owner_empty || self.nv.contains_key(&index) {
            return Err(REFUSED);
        }
        self.nv.insert(index, Index { public, value: 0 });
        Ok(vec![])
    }

    fn write(&mut self, cc: u32, b: &[u8], index: u32, mut ix: Index) -> Result<Vec<u8>, u32> {
        let written = ix.attributes() & WRITTEN != 0;
        let asked = self.session.written.is_none_or(|w| w == written);
        if self.session.digest[..] != ix.public[12..44] || !asked {
            return Err(REFUSED);
        }
        if cc != 0x134 && ix.attributes() & WRITELOCKED != 0 {
            return Err(0x148);
        }
        match cc {
            0x134 => {
                ix.value = if written { ix.value + 1 } else { self.highest + 1 };
                self.highest = self.highest.max(ix.value);
                ix.set(WRITTEN);
            }
            0x137 => {
                ix.value = u64::from_be_bytes(b[23..31].try_into().unwrap());
                ix.set(WRITTEN);
            }
            _ => ix.set(WRITELOCKED),
        }
        self.nv.insert(index, ix);
        Ok(vec![])
    }

    /// TPM2_Clear: what the owner defined is gone; counters keep counting on.
    pub fn clear(&mut self) {
        self.nv.retain(|_, ix| ix.attributes() & PLATFORMCREATE != 0);
        self.owner_empty = true;
    }
}
