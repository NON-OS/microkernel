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

//! The kernel setup choices, as the loader hands them over: a module of kind
//! `MODULE_KIND_SETUP`, 24 bytes. The loader and the kernel hold this file
//! each, byte for byte the same (nonos-bootloader/boot_proofs compares them),
//! so the writer and the reader check the same bounds.
//!
//! Layout: the magic, the version, the length of the whole, then one byte a
//! choice. A byte with no meaning yet is zero and refused when it is not.
//!
//! No crate paths here, so the host proofs mount this file as it is.

/// Module kinds 1 to 11 are taken; 0x20 to 0x27 are firmware files.
pub const MODULE_KIND_SETUP: u32 = 12;
pub const SETUP_MAGIC: [u8; 4] = *b"NSET";
pub const SETUP_VERSION: u16 = 1;
pub const SETUP_LEN: usize = 24;
/// How many choice bytes follow the eight of the header.
pub const CHOICES: usize = 16;

/* Where each choice sits, and how many values it has. */
pub const POLICY: usize = 0;
pub const STORAGE: usize = 1;
pub const USB_DISKS: usize = 2;
pub const SOUND: usize = 3;
pub const CAMERA: usize = 4;
pub const BLUETOOTH: usize = 5;
pub const NETWORK: usize = 6;
pub const CORES: usize = 7;
pub const MODE: usize = 8;
pub const ENTRY: usize = 9;
pub const START: usize = 10;
pub const WAIT: usize = 11;
pub const SERIAL: usize = 12;

/// Values below the limit are in range; a limit of 1 leaves only zero.
pub const LIMITS: [u8; CHOICES] = [2, 2, 2, 2, 2, 2, 3, 5, 5, 4, 2, 4, 2, 1, 1, 1];

/// What a machine runs with until a person chooses: the network off, the
/// menu waiting ten seconds, everything else as it is without setup.
pub const DEFAULTS: Choices = Choices([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0]);

pub const NETWORK_OFF: u8 = 0;
pub const NETWORK_WIRED: u8 = 1;
pub const NETWORK_ON: u8 = 2;

/// Processors the kernel may run on, by the value of `CORES`; 0 is all.
pub const CORE_COUNTS: [usize; 5] = [0, 1, 2, 4, 8];

/// Why a record is not taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    Length,
    Magic,
    /// A version this side does not know, older or newer.
    Version,
    /// A choice outside its values, or a reserved byte set.
    Value,
}

impl Refused {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Length => "its length is wrong",
            Self::Magic => "it is not a setup record",
            Self::Version => "its version is not known",
            Self::Value => "a value is out of range",
        }
    }
}

/// One value for every choice. Only `new` makes one, so every byte is
/// inside `LIMITS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choices([u8; CHOICES]);

impl Choices {
    pub fn new(raw: [u8; CHOICES]) -> Option<Self> {
        raw.iter().zip(LIMITS).all(|(v, limit)| *v < limit).then_some(Self(raw))
    }

    pub const fn bytes(&self) -> &[u8; CHOICES] {
        &self.0
    }

    pub const fn get(&self, slot: usize) -> u8 {
        self.0[slot]
    }

    /// `slot` set to `value`; false, and nothing changed, when out of range.
    pub fn set(&mut self, slot: usize, value: u8) -> bool {
        if slot >= CHOICES || value >= LIMITS[slot] {
            return false;
        }
        self.0[slot] = value;
        true
    }

    pub const fn hardened(&self) -> bool {
        self.0[POLICY] == 1
    }

    /// Nothing is written to a disk on this boot, whatever setup kept.
    pub const fn keeps_nothing(&self) -> bool {
        self.0[STORAGE] == 1
    }

    pub const fn network(&self) -> bool {
        self.0[NETWORK] != NETWORK_OFF
    }

    pub const fn wifi(&self) -> bool {
        self.0[NETWORK] == NETWORK_ON
    }

    pub const fn usb_disks(&self) -> bool {
        self.0[USB_DISKS] == 0
    }

    pub const fn sound(&self) -> bool {
        self.0[SOUND] == 0
    }

    pub const fn camera(&self) -> bool {
        self.0[CAMERA] == 0
    }

    pub const fn bluetooth(&self) -> bool {
        self.0[BLUETOOTH] == 0
    }

    pub const fn serial(&self) -> bool {
        self.0[SERIAL] == 0
    }

    /// Processors that may run, or `most` when all may.
    pub const fn cores(&self, most: usize) -> usize {
        match CORE_COUNTS[self.0[CORES] as usize] {
            0 => most,
            n if n < most => n,
            _ => most,
        }
    }

    pub fn encode(&self) -> [u8; SETUP_LEN] {
        let mut out = [0u8; SETUP_LEN];
        out[..4].copy_from_slice(&SETUP_MAGIC);
        out[4..6].copy_from_slice(&SETUP_VERSION.to_le_bytes());
        out[6..8].copy_from_slice(&(SETUP_LEN as u16).to_le_bytes());
        out[8..].copy_from_slice(&self.0);
        out
    }

    pub fn decode(raw: &[u8]) -> Result<Self, Refused> {
        if raw.len() != SETUP_LEN {
            return Err(Refused::Length);
        }
        if raw[..4] != SETUP_MAGIC {
            return Err(Refused::Magic);
        }
        if raw[4..6] != SETUP_VERSION.to_le_bytes() {
            return Err(Refused::Version);
        }
        if raw[6..8] != (SETUP_LEN as u16).to_le_bytes() {
            return Err(Refused::Length);
        }
        let mut choices = [0u8; CHOICES];
        choices.copy_from_slice(&raw[8..]);
        Self::new(choices).ok_or(Refused::Value)
    }
}
