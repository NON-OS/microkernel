// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Why a tree was not packed.

use std::fmt;
use std::path::Path;

use nonos_toolchain_bundle::{BundleError, MeetError, RegionError};

#[derive(Debug, PartialEq, Eq)]
pub enum PackError {
    /// A path the bundle cannot hold, and what it is.
    Unpackable(String, &'static str),
    /// A read or write of the host that failed, and its path.
    Io(String, String),
    /// The bundle the tree makes breaks a rule of the format.
    Bundle(BundleError),
    /// The bundle passed its budget: its size, the budget, and its largest
    /// entries with their sizes.
    OverBudget { size: u64, budget: u64, largest: Vec<(String, u64)> },
    /// The tree and its parts do not make one tree.
    Meet(MeetError),
    /// The set of bundles a region list cannot hold.
    Region(RegionError),
    /// A region longer than the host can hold in memory.
    TooLarge(u64),
    /// A region past the ceiling: its size and the ceiling.
    OverCeiling { size: u64, ceiling: u64 },
    /// A toolchain name no image ships, so it has no budget.
    NoBudget(String),
    /// The records of the bundles are not, byte for byte, the records the
    /// kernel bakes: the first name that differs, or the two counts.
    Records(String),
    /// A stick image whose partition table cannot take the region: the
    /// rule it breaks and the value.
    Table(&'static str, u64),
    /// A bundle of an image the kernel or vfs would not serve: its name,
    /// the step that refuses it and where.
    Unserved { name: String, step: &'static str, at: u64 },
}

impl PackError {
    pub(crate) fn io(path: &Path, e: &std::io::Error) -> PackError {
        PackError::Io(path.display().to_string(), e.to_string())
    }

    pub(crate) fn unpackable(path: &Path, what: &'static str) -> PackError {
        PackError::Unpackable(path.display().to_string(), what)
    }
}

impl From<BundleError> for PackError {
    fn from(e: BundleError) -> PackError {
        PackError::Bundle(e)
    }
}

impl From<MeetError> for PackError {
    fn from(e: MeetError) -> PackError {
        PackError::Meet(e)
    }
}

impl From<RegionError> for PackError {
    fn from(e: RegionError) -> PackError {
        PackError::Region(e)
    }
}

impl fmt::Display for PackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PackError::Unpackable(path, what) => write!(f, "pack: {path}: {what}"),
            PackError::Io(path, e) => write!(f, "pack: {path}: {e}"),
            PackError::Bundle(e) => write!(f, "pack: {e}"),
            PackError::OverBudget { size, budget, largest } => {
                write!(f, "pack: bundle of {size} bytes past its budget of {budget}; largest:")?;
                largest.iter().try_for_each(|(p, n)| write!(f, "\n  {n} {p}"))
            }
            PackError::Meet(e) => write!(f, "pack: {e}"),
            PackError::Region(e) => write!(f, "pack: {e}"),
            PackError::TooLarge(n) => write!(f, "pack: region of {n} bytes"),
            PackError::OverCeiling { size, ceiling } => {
                write!(f, "pack: region of {size} bytes past the ceiling of {ceiling}")
            }
            PackError::NoBudget(name) => write!(f, "pack: {name}: no budget"),
            PackError::Records(what) => write!(f, "pack: records differ from the kernel: {what}"),
            PackError::Table(rule, value) => write!(f, "pack: stick table: {rule} {value}"),
            PackError::Unserved { name, step, at } => write!(f, "check: {name}: {step} {at}"),
        }
    }
}
