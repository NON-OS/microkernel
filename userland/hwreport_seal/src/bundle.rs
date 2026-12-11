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

//! The bytes of the receipt. A reader takes them exactly or refuses them by name:
//! no version it does not know, no reserved field that is not zero, no
//! length past the end, and nothing left over.

pub const MAGIC: &[u8; 16] = b"NONOS-HWRECEIPT\n";
pub const VERSION: u16 = 1;
const HEAD: usize = 20;

/// The two parts, borrowed from the receipt they were read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sealed<'a> {
    pub report: &'a [u8],
    pub quote: &'a [u8],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    Magic,
    Version(u16),
    Reserved,
    Short,
    Trailing,
    /// `out` has too little room for the receipt.
    Room(usize),
    /// A part longer than a u32 can say.
    Size,
}

/// The receipt for `s`, written to `out`; its length.
pub fn write(s: &Sealed, out: &mut [u8]) -> Result<usize, Refused> {
    let r = u32::try_from(s.report.len()).map_err(|_| Refused::Size)?;
    let q = u32::try_from(s.quote.len()).map_err(|_| Refused::Size)?;
    let need = HEAD + 4 + s.report.len() + 4 + s.quote.len();
    let out = out.get_mut(..need).ok_or(Refused::Room(need))?;
    out[..16].copy_from_slice(MAGIC);
    out[16..18].copy_from_slice(&VERSION.to_le_bytes());
    out[18..20].copy_from_slice(&[0, 0]);
    let mut at = HEAD;
    for (len, part) in [(r, s.report), (q, s.quote)] {
        out[at..at + 4].copy_from_slice(&len.to_le_bytes());
        out[at + 4..at + 4 + part.len()].copy_from_slice(part);
        at += 4 + part.len();
    }
    Ok(need)
}

pub fn read(b: &[u8]) -> Result<Sealed<'_>, Refused> {
    if b.get(..16) != Some(MAGIC.as_slice()) {
        return Err(Refused::Magic);
    }
    let word = |at: usize| b.get(at..at + 2).map(|w| u16::from_le_bytes([w[0], w[1]]));
    let version = word(16).ok_or(Refused::Short)?;
    if version != VERSION {
        return Err(Refused::Version(version));
    }
    if word(18) != Some(0) {
        return Err(Refused::Reserved);
    }
    let (report, rest) = part(&b[HEAD..])?;
    let (quote, rest) = part(rest)?;
    if !rest.is_empty() {
        return Err(Refused::Trailing);
    }
    Ok(Sealed { report, quote })
}

fn part(b: &[u8]) -> Result<(&[u8], &[u8]), Refused> {
    let len = b.get(..4).ok_or(Refused::Short)?;
    let len = u32::from_le_bytes([len[0], len[1], len[2], len[3]]) as usize;
    let end = len.checked_add(4).ok_or(Refused::Short)?;
    let body = b.get(4..end).ok_or(Refused::Short)?;
    Ok((body, &b[end..]))
}
