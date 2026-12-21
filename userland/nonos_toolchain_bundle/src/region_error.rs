// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Why a region list was refused. Any one refusal refuses the whole list,
//! and the boot goes on with no toolchain.

use core::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegionError {
    /// Fewer bytes than the list, or a partition too small to hold it.
    Short,
    Magic,
    Version(u32),
    /// More bundles listed than a kernel holds records for.
    Count(u32),
    /// Nonzero bytes where the list keeps zeros, or a bad name, in the
    /// slot at this index; the count when past the slots.
    Reserved(u32),
    /// The bundle at this index names no baked record.
    Unknown(u32),
    /// The bundle at this index has a name an earlier one has.
    Repeat(u32),
    /// The bundle at this index starts off the boundary or inside the list.
    Start(u32),
    /// The bundle at this index runs past the partition.
    Past(u32),
    /// The bundle at this index starts before the one before it ends.
    Overlap(u32),
}

impl fmt::Display for RegionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RegionError::Short => f.write_str("region: short"),
            RegionError::Magic => f.write_str("region: magic"),
            RegionError::Version(v) => write!(f, "region: version {v}"),
            RegionError::Count(n) => write!(f, "region: bundle count {n}"),
            RegionError::Reserved(i) => write!(f, "region: slot {i}: reserved bytes"),
            RegionError::Unknown(i) => write!(f, "region: slot {i}: no record"),
            RegionError::Repeat(i) => write!(f, "region: slot {i}: name repeats"),
            RegionError::Start(i) => write!(f, "region: slot {i}: start"),
            RegionError::Past(i) => write!(f, "region: slot {i}: past the partition"),
            RegionError::Overlap(i) => write!(f, "region: slot {i}: over the bundle before"),
        }
    }
}
