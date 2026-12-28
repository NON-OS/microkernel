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

//! The hold of an update over a tools partition, driven alone: nothing
//! goes down before the list is settled, the partition is never dropped,
//! and settling leaves the queue of the update as it is without one.

use alloc::vec::Vec;

use nonos_toolchain_bundle::LIST_LEN;

use super::plan::Plan;
use super::queue::queue;
use super::step::Session;
use crate::image::NonosImage;
use crate::layout::{MIN_DISK_SECTORS, TOOLS_SECTORS};
use crate::sink::{BlockSink, SinkError};
use crate::store::StoreImage;
use crate::tools::copy_at;
use crate::writer::WriteError;

const TOTAL: u64 = MIN_DISK_SECTORS + TOOLS_SECTORS;

// A disk that takes every write and holds none, and reads nothing.
struct Disk(usize);

impl BlockSink for Disk {
    fn capacity_sectors(&mut self) -> Result<u64, SinkError> {
        Ok(TOTAL)
    }
    fn write_at(&mut self, _: u64, _: &[u8]) -> Result<(), SinkError> {
        self.0 += 1;
        Ok(())
    }
    fn read_at(&mut self, _: u64, _: &mut [u8]) -> Result<(), SinkError> {
        Err(SinkError(-5))
    }
    fn flush(&mut self) -> Result<(), SinkError> {
        Ok(())
    }
}

fn image() -> NonosImage<'static> {
    let b: &'static [u8] = &[1; 4096];
    let (kernel_approval, floor_approval) = (None, None);
    NonosImage {
        boot_efi: b,
        kernel_bin: b,
        boot_cfg: b,
        boot_trailer: b,
        boot_root: b,
        kernel_approval,
        floor_approval,
        firmware: &[],
    }
}

// An update plan over the layout an install with tools gives, or without.
fn kept(tools: bool) -> Plan<'static> {
    let mut plan =
        Plan::with_tools(TOTAL, &image(), StoreImage::empty(), [7; 100]).expect("a plan");
    plan.keep = true;
    if !tools {
        plan.layout.tools = None;
    }
    plan
}

fn shape(plan: &Plan<'_>) -> (Vec<(u64, usize)>, usize, usize) {
    let q = queue(plan);
    (q.jobs.iter().map(|j| (j.lba, j.len())).collect(), q.kept_from, q.table_from)
}

#[test]
fn an_update_over_a_tools_partition_writes_nothing_before_it_is_settled() {
    let mut session = Session::new(kept(true));
    let mut disk = Disk(0);
    assert!(session.tools_due());
    assert_eq!(session.step(&mut disk, 1 << 22).err(), Some(WriteError::UpdateTargetChanged));
    /* Past the check of the disk the first job makes, the hold answers. */
    session.done = 1;
    for _ in 0..3 {
        assert_eq!(session.step(&mut disk, 1 << 22).err(), Some(WriteError::ToolsUndecided));
    }
    assert_eq!(session.drop_tools(), Err(WriteError::ToolsUndecided), "never dropped");
    assert_eq!(session.plan.layout, kept(true).layout, "the layout as it was");
    assert_eq!(disk.0, 0);
}

#[test]
fn a_landed_copy_is_read_back_and_the_queue_is_unchanged() {
    assert_eq!(shape(&kept(true)), shape(&kept(false)));
    let mut session = Session::new(kept(true));
    let tools = session.tools_hold().expect("the hold");
    let list = alloc::vec![9u8; LIST_LEN];
    let elsewhere = copy_at(list.clone(), tools.first + 8, tools.sectors, true);
    assert_eq!(session.land_tools(&elsewhere), Err(WriteError::ToolsUndecided));
    session.land_tools(&copy_at(list.clone(), tools.first, tools.sectors, true)).expect("lands");
    assert!(!session.tools_due() && session.tools_hold().is_none());
    let tail = session.receipt_tail.as_ref().expect("the list for the read-back");
    assert_eq!((tail.lba, tail.bytes()), (tools.first, &list[..]));
    let (jobs, kept_from, table_from) = shape(&kept(false));
    let now: Vec<_> = session.jobs.iter().map(|j| (j.lba, j.len())).collect();
    assert_eq!((now, session.kept_from, session.table_from), (jobs, kept_from, table_from));
    let again = copy_at(list, tools.first, tools.sectors, true);
    assert_eq!(session.land_tools(&again), Err(WriteError::ToolsUndecided), "once");
}
