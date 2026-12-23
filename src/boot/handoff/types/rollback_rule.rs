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

//! The rollback record read from its bytes (rollback.rs): exactly 24 of
//! them, version 2, every enumerated byte a value it names and every
//! reserved byte zero. Anything else is refused whole, so the kernel never
//! reports a fact the loader did not mean.

use super::rollback::{ROLLBACK_KEY_DEVELOPMENT, ROLLBACK_LEN, ROLLBACK_VERSION};
use super::rollback::{ROLLBACK_SCHEME_BOTH, ROLLBACK_STATE_TPM};

/// What the record says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RollbackFacts {
    pub index: u64,
    pub floor: u64,
    pub state: u8,
    pub scheme: u8,
    pub key_class: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RollbackRefusal {
    Length,
    Version,
    State,
    Scheme,
    KeyClass,
    Reserved,
    /// Either end of the module outside the memory the kernel maps.
    Place,
}

impl RollbackRefusal {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Length => "rollback record of the wrong length",
            Self::Version => "rollback record of an unknown version",
            Self::State => "rollback record names an unknown floor state",
            Self::Scheme => "rollback record names an unknown signature scheme",
            Self::KeyClass => "rollback record names an unknown key class",
            Self::Reserved => "rollback record has a reserved byte set",
            Self::Place => "rollback record lies outside mapped memory",
        }
    }
}

/// Where a rollback module of `size` bytes at `base` is read, through
/// `translate` (a physical address to its virtual one): refused when its
/// length is not the record's, an empty one too, or when an end does not
/// translate.
pub fn place(
    base: u64,
    size: u64,
    translate: impl Fn(u64) -> Option<u64>,
) -> Result<u64, RollbackRefusal> {
    if size != ROLLBACK_LEN as u64 {
        return Err(RollbackRefusal::Length);
    }
    let last = base.checked_add(size - 1).ok_or(RollbackRefusal::Place)?;
    translate(last).ok_or(RollbackRefusal::Place)?;
    translate(base).ok_or(RollbackRefusal::Place)
}

fn u64_at(b: &[u8], at: usize) -> u64 {
    let mut le = [0u8; 8];
    le.copy_from_slice(&b[at..at + 8]);
    u64::from_le_bytes(le)
}

pub fn read(bytes: &[u8]) -> Result<RollbackFacts, RollbackRefusal> {
    if bytes.len() != ROLLBACK_LEN {
        return Err(RollbackRefusal::Length);
    }
    if bytes[18] != ROLLBACK_VERSION {
        return Err(RollbackRefusal::Version);
    }
    let (state, scheme, key_class) = (bytes[16], bytes[17], bytes[19]);
    if state > ROLLBACK_STATE_TPM {
        return Err(RollbackRefusal::State);
    }
    if scheme > ROLLBACK_SCHEME_BOTH {
        return Err(RollbackRefusal::Scheme);
    }
    if key_class > ROLLBACK_KEY_DEVELOPMENT {
        return Err(RollbackRefusal::KeyClass);
    }
    if bytes[20..].iter().any(|&b| b != 0) {
        return Err(RollbackRefusal::Reserved);
    }
    let (index, floor) = (u64_at(bytes, 0), u64_at(bytes, 8));
    Ok(RollbackFacts { index, floor, state, scheme, key_class })
}
