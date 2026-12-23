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

//! What this machine and this boot allow: which lines are locked, at what
//! value, and the plain reason. The rule every lock follows: setup may make
//! a boot stricter than the build and the chosen menu entry, never looser.
//! Pure, so the host proofs try every machine.

use super::table::{CONTRAST, DMA, LARGE, SLOTS};
use crate::handoff::types::setup as rec;

/// The menu entry this boot runs, as far as setup cares.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Entry {
    Standard,
    Hardened,
    Safe,
    AirGapped,
    Recovery,
}

impl Entry {
    /* The kernel starts no network in these, whatever is chosen here
     * (src/boot/handoff/api/profile.rs, network). */
    const fn has_network(self) -> bool {
        matches!(self, Self::Standard | Self::Hardened)
    }
}

/// The machine as the loader found it before setup opens.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Machine {
    /// The loader was built to refuse anything but a hardened boot.
    pub hardened_build: bool,
    pub entry: Entry,
    /// The checks of this boot are Hardened because of the saved policy.
    pub raised: bool,
    /// The boot menu asked for the installer.
    pub installing: bool,
    /// A development emulation build, which gives the DMA consent itself.
    pub emulation: bool,
    /// Secure Boot, its keys and a TPM that measures are all there.
    pub meets_hardened: bool,
    /// The TPM keeps the rollback floor, which every Hardened start needs.
    pub floor: bool,
    /// The firmware lists an IOMMU.
    pub iommu: bool,
    pub from_usb: bool,
    /// Whether the kernel starts the other cores itself.
    pub starts_cores: bool,
    /// Which of `table::MODES` the display offers. None: no display.
    pub modes: [bool; 5],
    /// A size of zero is not known.
    pub native: (u32, u32),
}

/// A value this boot fixes, and why.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Lock {
    pub value: u8,
    pub why: &'static [u8],
}

const fn at(value: u8, why: &'static [u8]) -> Option<Lock> {
    Some(Lock { value, why })
}

pub type Values = [u8; SLOTS];

impl Machine {
    pub fn has_display(&self) -> bool {
        self.modes.iter().any(|m| *m)
    }

    /// Whether this boot refuses anything but a hardened machine, before a
    /// person chooses anything.
    fn hardened_floor(&self) -> bool {
        self.hardened_build || self.entry == Entry::Hardened
    }

    /// The lock on `slot`, with the other values at `v`.
    pub fn lock(&self, slot: usize, v: &Values) -> Option<Lock> {
        match slot {
            rec::POLICY if self.hardened_build => at(1, b"Fixed by this build"),
            rec::POLICY if self.entry == Entry::Hardened => at(1, b"Chosen in the boot menu"),
            /* Offered only where it would start; one already kept can go. */
            rec::POLICY if v[rec::POLICY] == 0 && !(self.meets_hardened && self.iommu) => {
                at(0, b"Hardened needs Secure Boot, a TPM and an IOMMU")
            }
            rec::POLICY if v[rec::POLICY] == 0 && !self.floor => {
                at(0, b"Hardened needs the rollback floor kept in the TPM")
            }
            DMA if self.hardened_floor() || self.raised || v[rec::POLICY] == 1 => {
                at(0, b"Hardened never turns it off")
            }
            DMA if self.entry == Entry::AirGapped => at(0, b"Air-Gapped never turns it off"),
            DMA if self.emulation => at(1, b"Fixed by this emulation build"),
            /* It starts its Hardened entry and no other by itself. */
            rec::ENTRY if self.hardened_build => at(0, b"Fixed by this build"),
            rec::NETWORK if !self.entry.has_network() => {
                at(rec::NETWORK_OFF, b"The chosen menu entry has no network")
            }
            /* The installer writes to the disk it is told to. */
            rec::STORAGE if self.installing => at(0, b"Install N\xD8NOS writes to a disk"),
            rec::USB_DISKS if self.from_usb => at(0, b"N\xD8NOS started from a USB disk"),
            rec::SOUND if self.entry == Entry::Safe => at(1, b"Safe Mode starts no sound"),
            rec::CORES if !self.starts_cores => at(0, b"The firmware starts the cores"),
            rec::MODE if !self.has_display() => at(0, b"The firmware offers no display mode"),
            LARGE | CONTRAST if !self.has_display() => at(v[slot], b"There is no display"),
            _ => None,
        }
    }

    /// Whether `value` can be picked for `slot` when it is not locked.
    pub fn offers(&self, slot: usize, value: u8) -> bool {
        slot != rec::MODE || self.modes.get(value as usize).copied().unwrap_or(false)
    }

    /// What this boot runs with: `v` with every lock applied. A mode the
    /// display does not offer becomes the native one.
    pub fn effective(&self, v: &Values) -> Values {
        let mut out = *v;
        for slot in 0..SLOTS {
            if let Some(l) = self.lock(slot, &out) {
                out[slot] = l.value;
            } else if !self.offers(slot, out[slot]) {
                out[slot] = 0;
            }
        }
        out
    }
}
