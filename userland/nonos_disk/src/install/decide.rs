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

//! Which toolchains an install holds to, from its plan and what was
//! planned for it: a region to copy, a list to clear, or none. Any pairing
//! `plan_install` and `plan_update` do not make is refused before any
//! write, so a hand-built plan cannot skip the clear of an update or copy
//! a region its partition does not hold.

use super::planned::NoTools;
use super::run::Tools;
use crate::session::Plan;
use crate::tools::ToolsPlan;
use crate::writer::WriteError;

pub(super) fn decide(
    plan: &Plan<'_>,
    region: Option<ToolsPlan>,
    without: Option<NoTools>,
) -> Result<Tools, WriteError> {
    let Some(tools) = plan.layout.tools else {
        return match (plan.keep, region, without) {
            (true, None, Some(NoTools::NoPartition)) => Ok(Tools::Without(NoTools::NoPartition)),
            (false, None, Some(why)) if fresh_without(why) => Ok(Tools::Without(why)),
            _ => Err(WriteError::ToolsUndecided),
        };
    };
    match (region, without) {
        (Some(r), None) if r.region_len() <= tools.bytes() => Ok(Tools::Planned(r)),
        (None, Some(why)) if plan.keep && clears(why) => Ok(Tools::Clear(why)),
        _ => Err(WriteError::ToolsUndecided),
    }
}

// The reasons an install is planned without a tools partition.
fn fresh_without(why: NoTools) -> bool {
    match why {
        NoTools::Refused(_) | NoTools::Unread(_) | NoTools::Unlisted | NoTools::TooSmall => true,
        NoTools::RefusedAtCopy(_) | NoTools::NoPartition => false,
    }
}

// The reasons an update is planned to clear the list of its partition.
fn clears(why: NoTools) -> bool {
    match why {
        NoTools::Refused(_) | NoTools::Unread(_) | NoTools::Unlisted => true,
        NoTools::RefusedAtCopy(_) | NoTools::TooSmall | NoTools::NoPartition => false,
    }
}
