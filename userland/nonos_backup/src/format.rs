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

//! The file, byte by byte:
//!
//! magic "NBAK" | version u8 = 1 | m_kib u32 LE | t u8 | p u8 | salt[32]
//! | fingerprint[4] | day u32 LE | len u16 LE | ciphertext[len] | tag[16]
//!
//! The 53 bytes before the ciphertext are the header, authenticated whole.
//! The fingerprint is the first four bytes of the wallet's first account,
//! so a person can tell which wallet a file is for before typing anything. The day is that of the save, counted from 1 January 1970
//! in UTC, 0 when the clock was not set; a day says enough to tell two saves
//! apart and no more of when the person was at the machine.

use nonos_lock::argon2::Params;

pub const MAGIC: [u8; 4] = *b"NBAK";
pub const VERSION: u8 = 1;
pub const SALT_LEN: usize = 32;
pub const FINGERPRINT_LEN: usize = 4;
pub const HEADER_LEN: usize = 53;
pub const TAG_LEN: usize = 16;
/// 24 words of at most eight letters and the spaces between them fit well
/// inside this; anything longer is not a phrase.
pub const MAX_WORDS_LEN: usize = 512;

/// The bounds a version 1 file's cost must be inside to be worked on: the
/// memory of RFC 9106's second recommended set, from its passes up to the
/// most the Argon2 takes, one to four lanes.
pub const M_KIB: core::ops::RangeInclusive<u32> = 65_536..=65_536;
pub const PASSES: core::ops::RangeInclusive<u32> = 3..=16;
pub const LANES: core::ops::RangeInclusive<u32> = 1..=4;

/// Why a file is not opened. `Locked` is the only refusal made after the
/// key is derived: the password is wrong or the file was changed, and the
/// two are not told apart, as nothing can tell them apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// It does not start as a backup does.
    NotABackup,
    /// A version made after this wallet.
    Version,
    /// Cut, padded, or with a cost outside the bounds.
    Damaged,
    Locked,
}

impl Refused {
    /// What the person is told.
    pub fn said(self) -> &'static str {
        match self {
            Refused::NotABackup => "This is not a wallet backup file.",
            Refused::Version => "This backup was made by a newer wallet. Open it there.",
            Refused::Damaged => "This backup file is damaged and cannot be opened.",
            Refused::Locked => "The password is wrong, or the file is damaged. Nothing can tell which. Check Caps Lock and the keyboard layout, then try another copy of the file.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    pub params: Params,
    pub salt: [u8; SALT_LEN],
    pub fingerprint: [u8; FINGERPRINT_LEN],
    pub day: u32,
    pub len: u16,
}

impl Header {
    pub fn bytes(&self) -> [u8; HEADER_LEN] {
        let mut out = [0u8; HEADER_LEN];
        out[..4].copy_from_slice(&MAGIC);
        out[4] = VERSION;
        out[5..9].copy_from_slice(&self.params.m_kib.to_le_bytes());
        out[9] = self.params.t as u8;
        out[10] = self.params.p as u8;
        out[11..43].copy_from_slice(&self.salt);
        out[43..47].copy_from_slice(&self.fingerprint);
        out[47..51].copy_from_slice(&self.day.to_le_bytes());
        out[51..53].copy_from_slice(&self.len.to_le_bytes());
        out
    }

    /// The header of `file`, refused unless the file is exactly one header,
    /// its words and a tag, and its cost is inside the bounds. No key is
    /// derived for a file refused here.
    pub fn parse(file: &[u8]) -> Result<Header, Refused> {
        if file.len() < 5 || file[..4] != MAGIC {
            return Err(Refused::NotABackup);
        }
        match file[4] {
            VERSION => {}
            /* Versions count from 1: none was ever made below it. */
            0 => return Err(Refused::Damaged),
            _ => return Err(Refused::Version),
        }
        if file.len() < HEADER_LEN + TAG_LEN {
            return Err(Refused::Damaged);
        }
        let m_kib = u32::from_le_bytes([file[5], file[6], file[7], file[8]]);
        let params = Params { m_kib, t: u32::from(file[9]), p: u32::from(file[10]) };
        let len = u16::from_le_bytes([file[51], file[52]]);
        let bounded = M_KIB.contains(&params.m_kib)
            && PASSES.contains(&params.t)
            && LANES.contains(&params.p)
            && usize::from(len) <= MAX_WORDS_LEN;
        if !bounded || file.len() != HEADER_LEN + usize::from(len) + TAG_LEN {
            return Err(Refused::Damaged);
        }
        let mut salt = [0u8; SALT_LEN];
        salt.copy_from_slice(&file[11..43]);
        let mut fingerprint = [0u8; FINGERPRINT_LEN];
        fingerprint.copy_from_slice(&file[43..47]);
        let day = u32::from_le_bytes([file[47], file[48], file[49], file[50]]);
        Ok(Header { params, salt, fingerprint, day, len })
    }
}
