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

//! The attributes of an MFT record, each bounded inside the bytes the record
//! says it uses before its header is read further.

use alloc::vec::Vec;

use crate::le::{u16_at, u32_at, u64_at};
use crate::FsError;

pub(super) const DATA: u32 = 0x80;
pub(super) const INDEX_ROOT: u32 = 0x90;
pub(super) const INDEX_ALLOCATION: u32 = 0xA0;
pub(super) const ATTRIBUTE_LIST: u32 = 0x20;
const END: u32 = 0xFFFF_FFFF;

#[derive(Debug, Clone, Copy)]
pub(super) enum Body<'a> {
    Resident(&'a [u8]),
    NonResident { first_vcn: u64, runs: &'a [u8], size: u64, init: u64 },
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Attr<'a> {
    pub kind: u32,
    /// The name in UTF-16LE bytes; empty for the unnamed stream.
    pub name: &'a [u8],
    pub flags: u16,
    pub body: Body<'a>,
}

fn bad() -> FsError {
    FsError::Corrupt("attribute")
}

pub(super) fn attrs(rec: &[u8]) -> Result<Vec<Attr<'_>>, FsError> {
    let used = (u32_at(rec, 24) as usize).min(rec.len());
    let mut at = u16_at(rec, 20) as usize;
    let mut out = Vec::new();
    while at + 8 <= used {
        let kind = u32_at(rec, at);
        if kind == END {
            break;
        }
        let len = u32_at(rec, at + 4) as usize;
        if len < 24 || !len.is_multiple_of(8) || at + len > used {
            return Err(bad());
        }
        let a = &rec[at..at + len];
        let (name_len, name_at) = (a[9] as usize * 2, u16_at(a, 10) as usize);
        let name = a.get(name_at..name_at + name_len).ok_or_else(bad)?;
        let body = if a[8] == 0 {
            let (vlen, vat) = (u32_at(a, 16) as usize, u16_at(a, 20) as usize);
            Body::Resident(a.get(vat..vat + vlen).ok_or_else(bad)?)
        } else {
            if len < 64 {
                return Err(bad());
            }
            let runs = a.get(u16_at(a, 32) as usize..).ok_or_else(bad)?;
            let (size, init) = (u64_at(a, 48), u64_at(a, 56));
            Body::NonResident { first_vcn: u64_at(a, 16), runs, size, init: init.min(size) }
        };
        out.push(Attr { kind, name, flags: u16_at(a, 12), body });
        at += len;
    }
    Ok(out)
}

/// The UTF-16LE bytes of an attribute name, for comparing with one stored.
pub(super) fn named(a: &Attr, name: &str) -> bool {
    a.name.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).eq(name.encode_utf16())
}
