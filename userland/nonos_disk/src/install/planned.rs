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

//! The plan of a fresh install, with or without a tools partition. The
//! gate is asked first; a refusal, a stick that lists nothing or cannot be
//! read, or a disk too small for the partition is a plan without one, and
//! the install goes on.

use super::print::fingerprint;
use super::target::InstallTarget;
use crate::image::NonosImage;
use crate::layout::TOOLS_SECTORS;
use crate::session::{Plan, ENTROPY_BYTES};
use crate::sink::SECTOR_SIZE;
use crate::store::StoreImage;
use crate::tools::{ToolsError, ToolsPlan, ToolsRefusal, ToolsSource};
use crate::writer::WriteError;

/* Checked when built: a constant that overflows does not compile. */
const TOOLS_BYTES: u64 = TOOLS_SECTORS * SECTOR_SIZE as u64;

/// Why an install writes no toolchains.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoTools {
    /// The gate refused when the plan was made.
    Refused(ToolsRefusal),
    /// The stick listing or a bundle header was refused.
    Unread(ToolsError),
    /// The stick lists no bundle.
    Unlisted,
    /// The disk is too small for the tools partition.
    TooSmall,
    /// The gate refused again at the copy: an install leaves the partition
    /// out of its table, an update clears its list.
    RefusedAtCopy(ToolsRefusal),
    /// An update of a disk with no tools partition, which an update never
    /// adds (adr/0024, update).
    NoPartition,
}

/// A plan and the region it copies, or why it copies none. `Install::new`
/// refuses any pairing `plan_install` and `plan_update` do not make.
pub struct Planned<'a> {
    pub plan: Plan<'a>,
    pub tools: Option<ToolsPlan>,
    pub without: Option<NoTools>,
}

/// The plan for `target`, refused when the disk is not the one scanned.
pub fn plan_install<'a>(
    image: &NonosImage<'a>,
    store: StoreImage,
    entropy: [u8; ENTROPY_BYTES],
    target: &mut dyn InstallTarget,
    source: &mut dyn ToolsSource,
) -> Result<Planned<'a>, WriteError> {
    let total = target.sink().capacity_sectors()?;
    target.check_disk()?;
    if fingerprint(target.sink(), total)? != target.print() {
        return Err(WriteError::TargetChanged);
    }
    let tools = match target.tools_gate(image) {
        Err(why) => Err(NoTools::Refused(why)),
        Ok(()) => region(source, TOOLS_BYTES),
    };
    let without = match tools {
        Ok(tools) => match Plan::with_tools(total, image, store.clone(), entropy) {
            Ok(plan) => return Ok(Planned { plan, tools: Some(tools), without: None }),
            Err(WriteError::DiskTooSmall { .. }) => NoTools::TooSmall,
            Err(e) => return Err(e),
        },
        Err(why) => why,
    };
    let plan = Plan::new(total, image, store, entropy)?;
    Ok(Planned { plan, tools: None, without: Some(without) })
}

pub(super) fn region(source: &mut dyn ToolsSource, bytes: u64) -> Result<ToolsPlan, NoTools> {
    match ToolsPlan::read(source, bytes) {
        Ok(Some(tools)) => Ok(tools),
        Ok(None) => Err(NoTools::Unlisted),
        Err(e) => Err(NoTools::Unread(e)),
    }
}
