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

//! The setup record as the firmware keeps it between boots: the choices, the
//! number of the save, and a tag over both. With a TPM the tag is its seal
//! (security/tpm_nv/settings_mac.rs) and the number is that of its counter,
//! so an older record put back is refused. Without one the tag is a BLAKE3
//! hash, which finds damage and no more; the screens say so.
//!
//! Pure: the seal and the counter come in, so the host proofs and the fuzz
//! target run this file as it is.

use crate::handoff::types::setup::{self as rec, Choices, SETUP_LEN};

const MAGIC: [u8; 4] = *b"NSAV";
pub const VERSION: u16 = 1;
/// Magic, version, length, how it is sealed and three zeros, the counter,
/// the hand-off record whole, the tag.
pub const BODY: usize = 20 + SETUP_LEN;
pub const LEN: usize = BODY + 32;

const UNSEALED: u8 = 0;
const SEALED: u8 = 1;
/// What is sealed starts with this, so no other use of the key can stand in.
pub const DOMAIN: &[u8; 24] = b"NONOS:SETUP:SETTINGS:v1\0";
/// The seal is over the domain, then the body.
pub const SEALED_LEN: usize = DOMAIN.len() + BODY;

/// Why saved settings are not taken. Defaults are used instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The firmware kept another number of bytes, or lets a running system
    /// write the variable.
    Shape,
    Version,
    Changed,
    /// Real settings of this machine, but not the last saved.
    Older,
    /// Saved with no seal, and this machine has a TPM.
    NotSealed,
    /// Sealed, and no TPM answers for it now.
    NoTpm,
    Value,
}

impl Refused {
    pub const fn words(self) -> &'static [u8] {
        match self {
            Self::Shape => b"Refused: damaged",
            Self::Version => b"Refused: another version",
            Self::Changed => b"Refused: changed, or another Secure Boot policy",
            Self::Older => b"Refused: older settings put back",
            Self::NotSealed => b"Refused: not sealed by the TPM",
            Self::NoTpm => b"Refused: the TPM does not answer",
            Self::Value => b"Refused: a value out of range",
        }
    }
}

/// What the loader reads at the start of a boot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loaded {
    /// Nothing saved: the first boot of this machine.
    None,
    Kept {
        choices: Choices,
        sealed: bool,
    },
    Refused(Refused),
}

impl Loaded {
    pub fn choices(&self) -> Option<Choices> {
        match self {
            Self::Kept { choices, .. } => Some(*choices),
            _ => None,
        }
    }
}

/// How this machine protects what is saved.
pub trait Keeper {
    /// Whether the machine has a TPM, answering or not.
    fn has_tpm(&self) -> bool;
    fn seal(&mut self, data: &[u8; SEALED_LEN]) -> Option<[u8; 32]>;
    /// The save counter of the TPM as it is.
    fn counter(&mut self) -> Option<u64>;
    /// Move the counter on; its new value.
    fn next(&mut self) -> Option<u64>;
}

fn message(body: &[u8]) -> [u8; SEALED_LEN] {
    let mut m = [0u8; SEALED_LEN];
    m[..DOMAIN.len()].copy_from_slice(DOMAIN);
    m[DOMAIN.len()..].copy_from_slice(body);
    m
}

fn same(a: &[u8; 32], b: &[u8]) -> bool {
    b.len() == 32 && a.iter().zip(b).fold(0u8, |d, (x, y)| d | (x ^ y)) == 0
}

/// The record of `choices`. None when the TPM of the machine does not seal
/// it: nothing is then saved, and the choices hold for this boot alone.
pub fn save(k: &mut impl Keeper, choices: &Choices) -> Option<[u8; LEN]> {
    let sealed = k.has_tpm();
    let counter = if sealed { k.next()? } else { 0 };
    let mut out = [0u8; LEN];
    out[..4].copy_from_slice(&MAGIC);
    out[4..6].copy_from_slice(&VERSION.to_le_bytes());
    out[6..8].copy_from_slice(&(LEN as u16).to_le_bytes());
    out[8] = if sealed { SEALED } else { UNSEALED };
    out[12..20].copy_from_slice(&counter.to_le_bytes());
    out[20..BODY].copy_from_slice(&choices.encode());
    let m = message(&out[..BODY]);
    let tag = if sealed { k.seal(&m)? } else { *blake3::hash(&m).as_bytes() };
    out[BODY..].copy_from_slice(&tag);
    Some(out)
}

/// `raw`, as the firmware returned it. The tag is checked before anything
/// it covers is believed.
pub fn load(k: &mut impl Keeper, raw: Option<&[u8]>) -> Loaded {
    match raw {
        None => Loaded::None,
        Some(raw) => match read(k, raw) {
            Ok((choices, sealed)) => Loaded::Kept { choices, sealed },
            Err(r) => Loaded::Refused(r),
        },
    }
}

fn read(k: &mut impl Keeper, raw: &[u8]) -> Result<(Choices, bool), Refused> {
    if raw.len() < 8 || raw[..4] != MAGIC {
        return Err(Refused::Shape);
    }
    if raw[4..6] != VERSION.to_le_bytes() {
        return Err(Refused::Version);
    }
    if raw.len() != LEN || raw[6..8] != (LEN as u16).to_le_bytes() || raw[9..12] != [0; 3] {
        return Err(Refused::Shape);
    }
    let sealed = match raw[8] {
        UNSEALED => false,
        SEALED => true,
        _ => return Err(Refused::Shape),
    };
    match (sealed, k.has_tpm()) {
        (false, true) => return Err(Refused::NotSealed),
        (true, false) => return Err(Refused::NoTpm),
        _ => {}
    }
    let m = message(&raw[..BODY]);
    let tag = if sealed { k.seal(&m).ok_or(Refused::NoTpm)? } else { *blake3::hash(&m).as_bytes() };
    if !same(&tag, &raw[BODY..]) {
        return Err(Refused::Changed);
    }
    let mut counter = [0u8; 8];
    counter.copy_from_slice(&raw[12..20]);
    let expected = if sealed { k.counter().ok_or(Refused::NoTpm)? } else { 0 };
    if u64::from_le_bytes(counter) != expected {
        return Err(Refused::Older);
    }
    let choices = Choices::decode(&raw[20..BODY]).map_err(|r| match r {
        rec::Refused::Version => Refused::Version,
        _ => Refused::Value,
    })?;
    Ok((choices, sealed))
}
