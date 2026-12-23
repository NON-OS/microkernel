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

//! The plan of an update (adr/0024, update): a tools partition the disk
//! has is rewritten from the stick when the gate passes and the stick
//! lists a region that fits it, and its list is cleared otherwise, so no
//! bundle of an earlier release is served with the kernel written. A disk
//! with no tools partition gets none: an update writes no table.

use super::planned::{region, NoTools, Planned};
use super::target::InstallTarget;
use crate::session::Plan;
use crate::tools::ToolsSource;

/// `plan` is an update plan (`Plan::keep`); any other gets neither a
/// region nor a reason, which `Install::new` refuses.
pub fn plan_update<'a>(
    plan: Plan<'a>,
    target: &mut dyn InstallTarget,
    source: &mut dyn ToolsSource,
) -> Planned<'a> {
    let tools = match (plan.keep, plan.layout.tools) {
        (false, _) => return Planned { plan, tools: None, without: None },
        (true, None) => return Planned { plan, tools: None, without: Some(NoTools::NoPartition) },
        (true, Some(tools)) => tools,
    };
    let region = match target.tools_gate(&plan.image) {
        Err(why) => Err(NoTools::Refused(why)),
        Ok(()) => region(source, tools.bytes()),
    };
    match region {
        Ok(region) => Planned { plan, tools: Some(region), without: None },
        Err(why) => Planned { plan, tools: None, without: Some(why) },
    }
}
