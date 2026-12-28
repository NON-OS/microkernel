// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Whether a Boot#### option starts this loader, and what the loader does
//! about its own entry on a boot from a fixed disk. Pure, so the host proofs
//! mount this file as it is.
//!
//! An option boots this loader when its device path is the loader's own
//! full path, or that path's short form from its hard drive node on (UEFI
//! 2.10, 3.1.2), which firmware and efibootmgr both write.

/// Device path node type and subtype of a hard drive partition.
const MEDIA: u8 = 0x04;
const HARD_DRIVE: u8 = 0x01;

/// What to do about the loader's own entry this boot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plan {
    /// The entry for this path was placed on an earlier boot: entries are
    /// left alone.
    Nothing,
    /// An option for this loader exists already: record that and touch no
    /// option and no order.
    Mark(u16),
    /// The option this loader writes exists but BootOrder does not name it:
    /// a create cut short before its order. Put it first, then record.
    Place(u16),
    /// No option boots this loader: create one, put it first in BootOrder
    /// once, and record that.
    CreateAndPlace,
}

/// An option that boots this loader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Found {
    pub number: u16,
    /// Byte for byte the option this loader writes for its path.
    pub ours: bool,
    /// BootOrder names it.
    pub ordered: bool,
    /// BootOrder names it first.
    pub first: bool,
}

/// The plan from whether the loader's record exists for this path and which
/// option, if any, already boots it. An option of another's making is left
/// where it is; only the loader's own, left out of the order by a reset
/// between its two writes, is put in it.
///
/// An option that boots this loader and comes first in BootOrder is already
/// what a create would leave, so nothing at all is written: no option, no
/// order and no record.
pub fn plan(recorded: bool, found: Option<Found>) -> Plan {
    match (recorded, found) {
        (true, _) => Plan::Nothing,
        (false, Some(f)) if f.first => Plan::Nothing,
        (false, Some(f)) if f.ours && !f.ordered => Plan::Place(f.number),
        (false, Some(f)) => Plan::Mark(f.number),
        (false, None) => Plan::CreateAndPlace,
    }
}

/// Why a loader that may have started from this disk before finds no
/// record for its path, from the record the firmware returned, if any. The
/// record and the boot options live in the firmware's variable store, not
/// on the disk, so a copy of the disk started with a new store, or a store
/// that was cleared, has neither, and the entry is created again.
pub fn why_create(stored: Option<&[u8]>) -> &'static str {
    match stored {
        None => "the firmware holds no record of an earlier boot (a new or cleared variable store)",
        Some(_) => {
            "the record is for another device path (the disk, its partition or its slot changed)"
        }
    }
}

/// The option to plan from, among those that boot this loader: one BootOrder
/// names first if there is one, else the first found.
pub fn choose(found: &[Found]) -> Option<Found> {
    found.iter().copied().find(|f| f.first).or_else(|| found.first().copied())
}

/// Whether `entry`, an option's device path list, boots the loader whose
/// full device path is `own`.
pub fn boots_own(entry: &[u8], own: &[u8]) -> bool {
    let Some(len) = first_path(entry) else {
        return false;
    };
    let entry = &entry[..len];
    entry == own || hard_drive_at(own).is_some_and(|at| entry == &own[at..])
}

/// The length of the first device path in `list`, End node included, when
/// every node in it is well formed.
fn first_path(list: &[u8]) -> Option<usize> {
    let mut at = 0;
    loop {
        let head = list.get(at..at + 4)?;
        let len = usize::from(u16::from_le_bytes([head[2], head[3]]));
        if len < 4 || at + len > list.len() {
            return None;
        }
        at += len;
        if head[0] == 0x7F && head[1] == 0xFF {
            return Some(at);
        }
    }
}

/// The offset of the first hard drive node of a well-formed path.
fn hard_drive_at(path: &[u8]) -> Option<usize> {
    let mut at = 0;
    while let Some(head) = path.get(at..at + 4) {
        if head[0] == MEDIA && head[1] == HARD_DRIVE {
            return Some(at);
        }
        let len = usize::from(u16::from_le_bytes([head[2], head[3]]));
        if len < 4 || head[0] == 0x7F {
            return None;
        }
        at += len;
    }
    None
}
