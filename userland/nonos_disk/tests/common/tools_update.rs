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

//! An update of a disk installed with toolchains, as the window installer
//! drives one: the disk the test stick installed, once, and a newer stick
//! with other bundles, so the region an update writes is told from the one
//! it replaces. Mounted beside `entropy`, `files`, `install_run`,
//! `install_target`, `mem_disk`, `newer`, `tools_install`, `tools_keep`,
//! `tools_started` and `tools_stick`.

use std::sync::OnceLock;

use crate::install_target::TestTarget;
use crate::mem_disk::MemDisk;
use crate::tools_stick::{bundle, Stick};
use crate::{entropy, files, newer, tools_keep};
use nonos_disk::{BlockSink, Install, Installed, NonosImage, Plan, StoreImage, ToolsSource};
use nonos_disk::{MIN_DISK_SECTORS, TOOLS_SECTORS};

pub const TOTAL: u64 = MIN_DISK_SECTORS + TOOLS_SECTORS;

/// The bundles of the newer release: one renamed, one past a stream.
pub fn newer_stick() -> Stick {
    let files = vec![bundle("rust", 1_100_000, 4), bundle("go", 30, 5), bundle("zig", 5000, 6)];
    Stick { files, refuse: None, lie: None, list_fails: None }
}

/// A copy of the disk installed with the test stick, and what an update
/// finds on it.
pub fn kept() -> (MemDisk, Installed) {
    static DISK: OnceLock<(MemDisk, Installed)> = OnceLock::new();
    let (disk, found) = DISK.get_or_init(|| tools_keep::tools_disk(TOTAL));
    (MemDisk { sectors: disk.sectors, written: disk.written.clone() }, *found)
}

/// The image of the newer release, for the life of the test.
pub fn image() -> NonosImage<'static> {
    files::image(Box::leak(Box::new(newer::newer())))
}

/// The update of `disk` over `found`, its toolchains from `source`.
pub fn updating<S: BlockSink>(
    found: &Installed,
    disk: S,
    gates: Vec<Result<(), nonos_disk::ToolsRefusal>>,
    source: &mut dyn ToolsSource,
) -> Install<'static, TestTarget<S>> {
    let plan = Plan::keep(found, &image(), StoreImage::empty(), entropy::ENTROPY).expect("a plan");
    let mut t = crate::install_target::target(disk);
    t.gates = gates;
    let planned = nonos_disk::plan_update(plan, &mut t, source);
    Install::new(planned, t).expect("an update")
}
