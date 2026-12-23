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

//! The setup record as the firmware keeps it between boots: the choices and
//! the DMA consent, the number of the save, and a tag over all of them. With a TPM the tag is its seal
//! (security/tpm_nv/settings_mac.rs) and the number is that of its counter,
//! so an older record put back is refused. Without one the tag is a BLAKE3
//! hash, which finds damage and no more; the screens say so.
//!
//! A save writes the record under the next number, then moves the counter to
//! it. Power lost before the write leaves the settings as they were; power
//! lost after it leaves a record one step ahead, which the next boot takes,
//! moving the counter as the save would have. No other step is taken.
//!
//! A refused record is believed in one thing: when it asks for Hardened,
//! the boot stays Hardened until a person decides. That only raises the
//! policy, whoever wrote it.
//!
//! A TPM also keeps a mark that settings were saved once. With the mark and
//! no record, the record was deleted, and that is said instead of taking the
//! machine for a new one.
//!
//! Pure: the seal and the counter come in, so the host proofs and the fuzz
//! target run this file as it is.

use crate::handoff::types::setup::{self as rec, Choices, SETUP_LEN};

const MAGIC: [u8; 4] = *b"NSAV";
pub const VERSION: u16 = 1;
/// Magic, version, length, how it is sealed, the DMA consent, who wrote it, a
/// zero, the counter, the hand-off record whole, the tag.
pub const BODY: usize = 20 + SETUP_LEN;
pub const LEN: usize = BODY + 32;

const UNSEALED: u8 = 0;
const SEALED: u8 = 1;
/// Where the consent and the writer sit in the body.
const DMA: usize = 9;
const BY_MENU: usize = 10;
const ZERO: usize = 11;
/// What is sealed starts with this, so no other use of the key can stand in.
pub const DOMAIN: &[u8; 24] = b"NONOS:SETUP:SETTINGS:v1\0";
/// The seal is over the domain, then the body.
pub const SEALED_LEN: usize = DOMAIN.len() + BODY;

/// What one record holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub choices: Choices,
    /// One disk and one display may reach all memory where no IOMMU is used.
    pub dma: bool,
    /// The boot menu wrote it, to keep the consent: no person has been
    /// through setup yet.
    pub by_menu: bool,
}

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
    /// Saved once, as the TPM knows, and gone.
    Missing,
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
            Self::Missing => b"The saved settings are missing",
        }
    }

    /// The same, when the refused settings ask for Hardened.
    pub const fn words_hardened(self) -> &'static [u8] {
        match self {
            Self::Shape => b"Refused: damaged. Hardened until you decide",
            Self::Version => b"Refused: another version. Hardened until you decide",
            Self::Changed => b"Refused: changed. Hardened until you decide",
            Self::Older => b"Refused: older settings. Hardened until you decide",
            Self::NotSealed => b"Refused: not sealed. Hardened until you decide",
            Self::NoTpm => b"Refused: no TPM answers. Hardened until you decide",
            Self::Value => b"Refused: out of range. Hardened until you decide",
            /* No bytes are left to ask for it. */
            Self::Missing => self.words(),
        }
    }
}

/// What the loader reads at the start of a boot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loaded {
    /// Nothing saved, and no mark that anything was.
    None,
    Kept {
        settings: Settings,
        sealed: bool,
    },
    Refused {
        why: Refused,
        /// The refused bytes ask for Hardened.
        hardened: bool,
    },
}

impl Loaded {
    pub fn choices(&self) -> Option<Choices> {
        match self {
            Self::Kept { settings, .. } => Some(settings.choices),
            _ => None,
        }
    }

    pub fn dma(&self) -> bool {
        matches!(self, Self::Kept { settings, .. } if settings.dma)
    }

    /// Whether a person has been through setup, and what they saved holds.
    pub fn decided(&self) -> bool {
        matches!(self, Self::Kept { settings, .. } if !settings.by_menu)
    }

    /// Whether this boot is held to Hardened until a person decides: by the
    /// settings taken, or by what the refused ones ask for.
    pub fn hardened(&self) -> bool {
        match self {
            Self::None => false,
            Self::Kept { settings, .. } => settings.choices.hardened(),
            Self::Refused { hardened, .. } => *hardened,
        }
    }

    /// Settings refused before their bytes were judged, with what was read.
    pub fn refused(why: Refused, raw: &[u8]) -> Self {
        Self::Refused { why, hardened: asks_hardened(raw) }
    }
}

/// Whether bytes that were not taken hold a record that asks for Hardened.
fn asks_hardened(raw: &[u8]) -> bool {
    raw.get(20..BODY).is_some_and(|r| Choices::decode(r).is_ok_and(|c| c.hardened()))
}

/// How this machine protects what is saved.
pub trait Keeper {
    /// Whether the machine has a TPM, answering or not.
    fn has_tpm(&self) -> bool;
    fn seal(&mut self, data: &[u8; SEALED_LEN]) -> Option<[u8; 32]>;
    /// The save counter of the TPM as it is.
    fn counter(&mut self) -> Option<u64>;
    /// The counter for a save, begun when this TPM has none yet.
    fn begin(&mut self) -> Option<u64>;
    /// Move the counter one step on; its new value.
    fn next(&mut self) -> Option<u64>;
    /// Whether the TPM holds the mark that settings were saved.
    fn marked(&mut self) -> bool;
    /// Set it. A TPM that cannot is no reason to refuse a save.
    fn mark(&mut self);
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

/// Why nothing, or not all, of a save held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unsaved {
    /// The TPM of the machine did not seal the record: nothing was written.
    Seal,
    /// The firmware did not keep the record.
    Write,
    /// The record is kept, one step ahead of a counter that did not move.
    Count,
}

impl Unsaved {
    pub const fn words(self) -> &'static [u8] {
        match self {
            Self::Seal => b"Not saved: the TPM did not seal them. They hold for this start only",
            Self::Write => {
                b"Not saved: the firmware did not keep them. They hold for this start only"
            }
            Self::Count => b"Saved, but the TPM did not count the save. The next start finishes it",
        }
    }
}

/// Save `settings`: the record under the next number to `write`, then the
/// mark and the counter to that number. Whether the record is sealed.
pub fn save(
    k: &mut impl Keeper,
    settings: &Settings,
    write: impl FnOnce(&[u8; LEN]) -> bool,
) -> Result<bool, Unsaved> {
    let sealed = k.has_tpm();
    let number = if sealed { next_number(k).ok_or(Unsaved::Seal)? } else { 0 };
    let out = record(k, settings, sealed, number).ok_or(Unsaved::Seal)?;
    if !write(&out) {
        return Err(Unsaved::Write);
    }
    if sealed {
        k.mark();
    }
    if sealed && k.next() != Some(number) {
        return Err(Unsaved::Count);
    }
    Ok(sealed)
}

/// What a save would come to on this machine, for the screen to say before
/// a person decides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keeping {
    Sealed,
    /// Kept by the firmware alone: there is no TPM.
    Unsealed,
    /// A TPM that gives no seal: `save` writes nothing.
    ThisStart,
}

impl Keeping {
    /// Asks for one seal, over a body no save writes, and keeps nothing.
    pub fn of(k: &mut impl Keeper) -> Self {
        if !k.has_tpm() {
            return Self::Unsealed;
        }
        match k.seal(&message(&[0; BODY])) {
            Some(_) => Self::Sealed,
            None => Self::ThisStart,
        }
    }

    /// At the foot of the options.
    pub const fn note(self) -> &'static [u8] {
        match self {
            Self::Sealed => b"Saves stay on this machine",
            Self::Unsealed => b"No TPM: saves not sealed",
            Self::ThisStart => b"Saves last this start only",
        }
    }

    /// Over the list of changes. The look of the screens is a variable of
    /// its own, which no seal covers.
    pub const fn review(self) -> &'static [u8] {
        match self {
            Self::Sealed => b"They hold from this start on, until they are changed here again.",
            Self::Unsealed => {
                b"They hold from this start on. With no TPM they are not sealed, so setup cannot tell \
                  if something else changes them."
            }
            Self::ThisStart => {
                b"The TPM cannot seal them, so they hold for this start only. Large text and high \
                  contrast are still kept."
            }
        }
    }
}

fn next_number(k: &mut impl Keeper) -> Option<u64> {
    k.begin()?.checked_add(1)
}

fn record(
    k: &mut impl Keeper,
    settings: &Settings,
    sealed: bool,
    number: u64,
) -> Option<[u8; LEN]> {
    let mut out = [0u8; LEN];
    out[..4].copy_from_slice(&MAGIC);
    out[4..6].copy_from_slice(&VERSION.to_le_bytes());
    out[6..8].copy_from_slice(&(LEN as u16).to_le_bytes());
    out[8] = if sealed { SEALED } else { UNSEALED };
    out[DMA] = settings.dma as u8;
    out[BY_MENU] = settings.by_menu as u8;
    out[12..20].copy_from_slice(&number.to_le_bytes());
    out[20..BODY].copy_from_slice(&settings.choices.encode());
    let m = message(&out[..BODY]);
    let tag = if sealed { k.seal(&m)? } else { *blake3::hash(&m).as_bytes() };
    out[BODY..].copy_from_slice(&tag);
    Some(out)
}

/// `raw`, as the firmware returned it. The tag is checked before anything
/// it covers is believed.
pub fn load(k: &mut impl Keeper, raw: Option<&[u8]>) -> Loaded {
    match raw {
        None if k.has_tpm() && k.marked() => Loaded::refused(Refused::Missing, &[]),
        None => Loaded::None,
        Some(raw) => match read(k, raw) {
            Ok((settings, sealed)) => Loaded::Kept { settings, sealed },
            Err(why) => Loaded::refused(why, raw),
        },
    }
}

fn read(k: &mut impl Keeper, raw: &[u8]) -> Result<(Settings, bool), Refused> {
    if raw.len() < 8 || raw[..4] != MAGIC {
        return Err(Refused::Shape);
    }
    if raw[4..6] != VERSION.to_le_bytes() {
        return Err(Refused::Version);
    }
    if raw.len() != LEN || raw[6..8] != (LEN as u16).to_le_bytes() {
        return Err(Refused::Shape);
    }
    if raw[DMA] > 1 || raw[BY_MENU] > 1 || raw[ZERO] != 0 {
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
    let number = u64::from_le_bytes(counter);
    let expected = if sealed { k.counter().ok_or(Refused::NoTpm)? } else { 0 };
    let ahead = sealed && expected.checked_add(1) == Some(number);
    if number != expected && !ahead {
        return Err(Refused::Older);
    }
    let choices = Choices::decode(&raw[20..BODY]).map_err(|r| match r {
        rec::Refused::Version => Refused::Version,
        _ => Refused::Value,
    })?;
    /* A save the power was lost in: finish it, so the settings before it are
     * the older ones from here on. */
    if ahead {
        let _ = k.next();
    }
    if sealed && !k.marked() {
        k.mark();
    }
    Ok((Settings { choices, dma: raw[DMA] == 1, by_menu: raw[BY_MENU] == 1 }, sealed))
}
