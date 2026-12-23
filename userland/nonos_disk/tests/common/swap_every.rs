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
//! beside `install_run`, `install_target`, `mem_disk` and `swap_disk`.

use crate::install_run;
use crate::install_target::TestTarget;
use crate::mem_disk::MemDisk;
use crate::swap_disk::SwapDisk;
use nonos_disk::{Install, ToolsSource, WriteError};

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
