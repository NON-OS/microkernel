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

//! Why a copy of the tools partition stopped. Each stop leaves the list of
//! the target zero, so the kernel of the installed disk serves no bundle
//! from it and the boot goes on (adr/0024, region).

use core::fmt;

use nonos_toolchain_bundle::{BundleError, RegionError};

use crate::describe::size_text;
use crate::sink::SinkError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolsError {
    /// MkToolchainList failed with this errno.
    List(i64),
    /// The kernel lists more bundles than a kernel holds records for.
    Count,
    /// The bundle at this index has a name, header or record the format
    /// refuses, or a header that disagrees with its listing.
    Bundle(u64, BundleError),
    /// The list that places the bundles cannot be laid out.
    Region(RegionError),
    /// The region needs more bytes than the partition has.
    TooLarge { needed: u64, have: u64 },
    /// MkToolchainRead of the bundle at this index failed with this errno.
    Read(u64, i64),
    /// The chunks streamed of the bundle at this index do not make the
    /// root the kernel listed for it.
    Root(u64),
    /// The target refused a transfer.
    Sink(SinkError),
    /// A transfer at this offset would reach past the partition or is off
    /// a sector.
    Outside { offset: u64 },
    /// A sector read back is not what was written.
    Mismatch { lba: u64 },
    /// A sector or byte count past what 64 bits hold.
    Overflow,
}

impl From<SinkError> for ToolsError {
    fn from(e: SinkError) -> ToolsError {
        ToolsError::Sink(e)
    }
}

impl fmt::Display for ToolsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ToolsError::List(e) => write!(f, "the toolchain list failed ({e})"),
            ToolsError::Count => f.write_str("more toolchains listed than a kernel holds"),
            ToolsError::Bundle(i, e) => write!(f, "toolchain {i} refused: {e}"),
            ToolsError::Region(e) => write!(f, "the toolchain list: {e}"),
            ToolsError::TooLarge { needed, have } => {
                let over = size_text(needed.saturating_sub(*have));
                write!(f, "the toolchains are {over} over the {} partition", size_text(*have))
            }
            ToolsError::Read(i, e) => write!(f, "toolchain {i} could not be read ({e})"),
            ToolsError::Root(i) => write!(f, "toolchain {i} did not hash to its root"),
            ToolsError::Sink(e) => write!(f, "the disk refused a transfer ({})", e.0),
            ToolsError::Outside { offset } => {
                write!(f, "a transfer at {offset} past the partition or off a sector")
            }
            ToolsError::Mismatch { lba } => write!(f, "sector {lba} read back differs"),
            ToolsError::Overflow => f.write_str("a toolchain size past 64 bits"),
        }
    }
}
