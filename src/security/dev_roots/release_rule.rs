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

//! The rule for a release root: a developer root that admits one release of
//! one app, built on another machine (userland/nonos_dev_root). Pure, and
//! naming nothing outside this file, so it is proved about the code that
//! runs (kernel_proofs tests every case on the host).
//!
//! The tree of a release root holds the app at slot 0 and padding in every
//! other slot, so its root commits to the measurement and the caps of that
//! one program. The person enrols it on the consent strip, which shows the
//! caps the trailer folds to, never caps a caller names beside it.

/// The most roots the table holds, of every kind. Full refuses: no root is
/// ever evicted to make room for another.
pub const MAX_ROOTS: usize = 16;

/// Slots kept for whole roots enrolled at the console or in setup: release
/// roots never take them, so a person can always enrol a developer root.
pub const CONSOLE_RESERVED: usize = 4;

/// The most release roots the table holds.
pub const MAX_RELEASE: usize = MAX_ROOTS - CONSOLE_RESERVED;

/// The longest app name a release root keeps, the consent strip bound.
pub const APP_MAX: usize = 32;

/// The slot of a release tree that holds the app; every other slot is
/// padding, so a trailer at any other slot names no program.
pub const APP_SLOT: u8 = 0;

/// The policy epoch a release root is folded under, pinned: a root enrolled
/// now never comes to admit a context of another epoch.
pub const RELEASE_EPOCH: u64 = 1;

/// What a release root holds beyond the root: the caps its app is folded
/// with, and the app and release the person was shown, for the record of
/// its removal and for Settings to list.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Pin {
    pub caps: u64,
    pub release: u64,
    pub app: [u8; APP_MAX],
    pub app_len: u8,
}

impl Pin {
    /// The app name as the person was shown it.
    pub fn app(&self) -> &[u8] {
        &self.app[..(self.app_len as usize).min(APP_MAX)]
    }
}

/// Why a release root may not be asked for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refusal {
    /// The caps folded into slot 0 reach past the ceiling: refused before
    /// anything is shown.
    BeyondCeiling,
    /// The trailer opens a slot other than the app slot.
    NotAppSlot,
    /// An all-zero root, which is what an uninitialised buffer looks like.
    EmptyRoot,
    /// The root is already held, under any authority, or is the root of the
    /// vendor or of this machine.
    Taken,
    /// Every slot of the table is held, or every slot a release may take.
    Full,
}

/// Whether the person may be asked to enrol `root`, folded from a trailer
/// at `slot` with `caps`, under `ceiling`. `taken` says the root is already
/// held or is the vendor or local root; `full` that no slot is free to a
/// release (table::release_full).
pub fn may_enrol(
    slot: Option<u8>,
    caps: u64,
    ceiling: u64,
    root: &[u8; 32],
    taken: bool,
    full: bool,
) -> Result<(), Refusal> {
    if caps & !ceiling != 0 {
        return Err(Refusal::BeyondCeiling);
    }
    if slot != Some(APP_SLOT) {
        return Err(Refusal::NotAppSlot);
    }
    if *root == [0u8; 32] {
        return Err(Refusal::EmptyRoot);
    }
    if taken {
        return Err(Refusal::Taken);
    }
    if full {
        return Err(Refusal::Full);
    }
    Ok(())
}
