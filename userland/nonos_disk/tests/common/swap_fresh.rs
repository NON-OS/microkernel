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

//! The installs a swap test starts, and the disk swapped in. Mounted
//! beside `entropy`, `files`, `install_target`, `mem_disk`, `swap_disk`,
//! `tools_started` and `tools_stick`.

use crate::install_target::{target, TestTarget};
use crate::mem_disk::MemDisk;
use crate::swap_disk::SwapDisk;
use crate::{entropy, files, tools_started, tools_stick};
use nonos_disk::{BlockSink, Install, NoTools, Plan, Planned, StoreImage};
use nonos_disk::{ToolsRefusal, MIN_DISK_SECTORS, TOOLS_SECTORS};

pub const TOTAL: u64 = MIN_DISK_SECTORS + TOOLS_SECTORS;

/// A disk with bytes of its own in its first and last sectors.
pub fn other() -> MemDisk {
    let mut d = MemDisk::new(TOTAL);
    d.write_at(0, &[0xEE; 512]).unwrap();
    d.write_at(TOTAL - 1, &[0xEE; 512]).unwrap();
    d
}

pub fn leak<T>(value: T) -> &'static T {
    Box::leak(Box::new(value))
}

pub fn fresh(
    tools: bool,
    gates: Vec<Result<(), ToolsRefusal>>,
) -> impl Fn(SwapDisk) -> Install<'static, TestTarget<SwapDisk>> {
    let image = files::image(leak(files::files()));
    move |disk| {
        let mut t = target(disk);
        t.gates = gates.clone();
        if tools {
            return tools_started::started(t, &image, &mut tools_stick::stick());
        }
        let plan = Plan::new(TOTAL, &image, StoreImage::empty(), entropy::ENTROPY).unwrap();
        let planned = Planned { plan, tools: None, without: Some(NoTools::Unlisted) };
        Install::new(planned, t).unwrap()
    }
}
