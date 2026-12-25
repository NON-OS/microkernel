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

//! What one disk asked for the boot disk comes to, from what asking it
//! showed (boot_row.rs). Pure, so `kernel_proofs` holds it.
//!
//! A failed read is never taken for a disk without NONOS: the sector it
//! could not read may hold it. Two answers are not reads that failed. A
//! block-wire driver still serving that refuses a size because no disk is
//! at that unit (ENXIO, no device, no medium) has said its unit is empty:
//! it serves only after its scan, so its empty units answer so for the
//! boot. The stick driver says the same while it still looks for a stick,
//! so from it that answer is only a wait. And a disk whose table does not
//! hold the loader partition is never the boot disk, whatever a sector it
//! could not read holds.

use super::BlockDeviceError as E;

/// What asking one disk showed; `at` is where its store and plan lie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Asked<P> {
    /// The store or plan where its table puts them; `names_b` when the
    /// table holds the partition the loader came from.
    Layout { names_b: bool, at: P },
    /// Read whole, with neither structure.
    Whole { names_b: bool },
    /// The store or plan sector could not be read.
    SectorFailed { names_b: bool, e: E },
    /// Too small, blocks not of 512 bytes, or another system over the
    /// fixed sectors.
    NotFit,
    /// The driver gave no size.
    NoSize(E),
    /// LBA 1 or the entry array could not be read.
    NoTable(E),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RowClass<P> {
    /// The boot disk; with no partition named, the first NONOS disk.
    Keep(P),
    /// A NONOS disk the loader did not come from.
    Other(P),
    /// Not the boot disk.
    NotIt,
    /// The boot disk, read whole, with neither the store nor the plan.
    Empty,
    /// It cannot say now.
    Unread(E),
}

/// `b_named`: the loader named its partition. `serving`: the driver asked
/// says an empty unit for the boot (boot_groups.rs empty_final), and is
/// the same live instance after the ask as before it.
pub(super) fn row_of<P>(a: Asked<P>, b_named: bool, serving: bool) -> RowClass<P> {
    match a {
        Asked::Layout { names_b, at } if names_b || !b_named => RowClass::Keep(at),
        Asked::Layout { at, .. } => RowClass::Other(at),
        Asked::Whole { names_b: true } => RowClass::Empty,
        Asked::Whole { names_b: false } | Asked::NotFit => RowClass::NotIt,
        Asked::SectorFailed { names_b: false, .. } if b_named => RowClass::NotIt,
        Asked::SectorFailed { e, .. } => RowClass::Unread(e),
        Asked::NoSize(e) if serving && empty_unit(e) => RowClass::NotIt,
        Asked::NoSize(e) | Asked::NoTable(e) => RowClass::Unread(e),
    }
}

/// A size refused for want of a disk at that unit: ENXIO reads as
/// OutOfRange, no device and no medium as Dead (wire/map.rs).
pub(super) fn empty_unit(e: E) -> bool {
    matches!(e, E::OutOfRange | E::Dead)
}
