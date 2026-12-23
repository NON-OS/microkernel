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

//! Every write of an install, with the disk swapped before it. Mounted
//! beside `entropy`, `files`, `install_run`, `install_target`, `mem_disk`,
//! `swap_disk`, `tools_started` and `tools_stick`.

use crate::install_target::{target, TestTarget};
use crate::mem_disk::MemDisk;
use crate::swap_disk::SwapDisk;
use crate::{entropy, files, install_run, tools_started, tools_stick};
use nonos_disk::{BlockSink, Install, NoTools, Plan, Planned, StoreImage, ToolsSource, WriteError};
use nonos_disk::{ToolsRefusal, MIN_DISK_SECTORS, TOOLS_SECTORS};

pub const TOTAL: u64 = MIN_DISK_SECTORS + TOOLS_SECTORS;

/// Each write of the install that `start` makes, with the disk swapped
/// for `other` before it: refused, and `other` untouched.
pub fn every_swap(
    start: &dyn Fn(SwapDisk) -> Install<'static, TestTarget<SwapDisk>>,
    disk: &dyn Fn() -> MemDisk,
    other: &dyn Fn() -> MemDisk,
    source: &mut dyn ToolsSource,
    budget: usize,
) {
    let mut whole = start(SwapDisk::new(disk(), other(), usize::MAX));
    whole.target_mut().disk.armed = true;
    install_run::run(&mut whole, source).expect("the install with no swap");
    let writes = whole.target_mut().disk.writes;
    assert!(writes > 8, "{writes} writes");
    for after in 0..writes {
        let mut install = start(SwapDisk::new(disk(), other(), after));
        install.target_mut().disk.armed = true;
        let mut e = None;
        for _ in 0..1_000_000 {
            if let Err(err) = install.step(source, budget) {
                e = Some(err);
                break;
            }
        }
        let update_saw = after == 0 && e == Some(WriteError::UpdateTargetChanged);
        assert!(update_saw || e == Some(WriteError::TargetChanged), "before write {after}: {e:?}");
        assert_eq!(install.step(source, budget).err(), e, "for good, after {after}");
        let swap = &install.target_mut().disk;
        assert_eq!(swap.writes, after, "the disk chosen took the writes before");
        assert!(swap.b.written == other().written, "the other disk took no byte at {after}");
    }
}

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
