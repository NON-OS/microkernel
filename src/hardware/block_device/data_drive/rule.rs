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

//! A data drive: a second disk, never the NONOS disk, that holds a package
//! drive image (userland/nonos_pkg_drive: "NONOSPKD" at byte 0, its role,
//! 1 packages or 2 models, at byte 12) and is only ever read. One drive per
//! role, kept only once its signed header verifies (header_rule.rs); a
//! second verified drive of a role is refused. The kernel checks no chunk:
//! readers check every chunk against the tree roots in the header, which
//! the kernel serves from its verified copy. Pure, so kernel_proofs holds it.

pub(crate) const MAGIC: &[u8; 8] = b"NONOSPKD";
pub(crate) const SECTOR: u64 = 512;
/// Sixty-four sectors, what every block driver takes in one request.
pub(crate) const MAX_READ: u64 = 32 * 1024;
pub(crate) const PACKAGES: u8 = 1;
pub(crate) const MODELS: u8 = 2;

/// The role sector 0 names, or None for any other disk.
pub(crate) fn role_of(sector0: &[u8]) -> Option<u8> {
    if sector0.len() < 16 || &sector0[..8] != MAGIC {
        return None;
    }
    let role = u32::from_le_bytes([sector0[12], sector0[13], sector0[14], sector0[15]]);
    match role {
        1 => Some(PACKAGES),
        2 => Some(MODELS),
        _ => None,
    }
}

/// What became of a disk offered as the drive of a role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Offer {
    /// The drive of the role from now on.
    Kept,
    /// Already the drive of the role.
    Again,
    /// The role has another drive: this one is not used.
    Duplicate,
    /// It is the disk NONOS lives on, which is never a data drive.
    NonosDisk,
}

/// The kept drive of each role, with its size in sectors.
pub(crate) struct Drives<B> {
    by: [Option<(B, u64)>; 2],
}

impl<B: Copy + PartialEq> Drives<B> {
    pub(crate) const fn new() -> Self {
        Drives { by: [None, None] }
    }

    /// `disk` (`sectors` long) holds a drive of `role`; `nonos` is the
    /// NONOS disk, if one is kept.
    pub(crate) fn offer(&mut self, role: u8, disk: B, sectors: u64, nonos: Option<B>) -> Offer {
        if nonos == Some(disk) {
            return Offer::NonosDisk;
        }
        let Some(slot) = self.by.get_mut(usize::from(role).wrapping_sub(1)) else {
            return Offer::Duplicate;
        };
        match slot {
            None => {
                *slot = Some((disk, sectors));
                Offer::Kept
            }
            Some((kept, _)) if *kept == disk => Offer::Again,
            Some(_) => Offer::Duplicate,
        }
    }

    /// `role` has no drive now (its disk failed or changed); the next pass
    /// may keep another.
    pub(crate) fn forget(&mut self, role: u8) {
        if let Some(slot) = self.by.get_mut(usize::from(role).wrapping_sub(1)) {
            *slot = None;
        }
    }

    /// The drive of `role` and its size, if one is kept.
    pub(crate) fn get(&self, role: u8) -> Option<(B, u64)> {
        *self.by.get(usize::from(role).wrapping_sub(1))?
    }
}

/// Why a read of a drive is refused before any disk is asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// Not whole sectors, none, or more than MAX_READ.
    Length,
    /// Past the last sector of the drive.
    Range,
}

/// Whether `len` bytes from sector `lba` may be read from a drive of
/// `sectors` sectors.
pub(crate) fn bound(lba: u64, len: u64, sectors: u64) -> Result<(), Shape> {
    if len == 0 || !len.is_multiple_of(SECTOR) || len > MAX_READ {
        return Err(Shape::Length);
    }
    match lba.checked_add(len / SECTOR) {
        Some(end) if end <= sectors => Ok(()),
        _ => Err(Shape::Range),
    }
}
