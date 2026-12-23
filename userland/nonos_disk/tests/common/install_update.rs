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

//! An update as an installer starts one: planned over a target with the
//! gate asked, then the install made. Mounted beside `install_target`.

use crate::install_target::{target, TestTarget};
use nonos_disk::{plan_update, BlockSink, Install, Plan, ToolsSource};

/// The update `plan` of `disk`, its toolchains from `source`.
pub fn updating<'a, S: BlockSink>(
    plan: Plan<'a>,
    disk: S,
    source: &mut dyn ToolsSource,
) -> Install<'a, TestTarget<S>> {
    let mut t = target(disk);
    let planned = plan_update(plan, &mut t, source);
    Install::new(planned, t).expect("an update")
}
