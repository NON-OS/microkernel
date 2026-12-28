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

//! The hold of a session over a plan with a tools partition, driven alone:
//! nothing from the store on goes down until a copy done in the very
//! partition lands, or the partition is dropped at the hold.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use nonos_toolchain_bundle::LIST_LEN;

use super::plan::Plan;
use super::step::Session;
use crate::image::NonosImage;
use crate::layout::{MIN_DISK_SECTORS, TOOLS_SECTORS};
use crate::sink::{BlockSink, SinkError};
use crate::store::StoreImage;
use crate::tools::copy_at;
use crate::writer::WriteError;

const TOTAL: u64 = MIN_DISK_SECTORS + TOOLS_SECTORS;

#[derive(Default)]
struct Disk(BTreeMap<u64, Vec<u8>>);

impl BlockSink for Disk {
    fn capacity_sectors(&mut self) -> Result<u64, SinkError> {
        Ok(TOTAL)
    }
    fn write_at(&mut self, lba: u64, data: &[u8]) -> Result<(), SinkError> {
        self.0.insert(lba, data.to_vec());
        Ok(())
    }
    fn read_at(&mut self, _: u64, _: &mut [u8]) -> Result<(), SinkError> {
        Err(SinkError(-5))
    }
    fn flush(&mut self) -> Result<(), SinkError> {
        Ok(())
    }
}

fn held<'a>(image: &NonosImage<'a>, disk: &mut Disk) -> Session<'a> {
    let plan = Plan::with_tools(TOTAL, image, StoreImage::empty(), [7; 100]).expect("a plan");
    let mut session = Session::new(plan);
    while !session.tools_due() {
        session.step(disk, 1 << 22).expect("a step before the hold");
    }
    session
}

fn image() -> NonosImage<'static> {
    let b: &'static [u8] = &[1; 4096];
    let (boot_efi, kernel_bin, boot_cfg, boot_trailer, boot_root) = (b, b, b, b, b);
    let (kernel_approval, floor_approval) = (None, None);
    NonosImage {
        boot_efi,
        kernel_bin,
        boot_cfg,
        boot_trailer,
        boot_root,
        kernel_approval,
        floor_approval,
        firmware: &[],
    }
}

#[test]
fn a_bare_hold_writes_no_plan_and_no_table_over_an_open_partition() {
    let mut disk = Disk::default();
    let mut session = held(&image(), &mut disk);
    let before = disk.0.len();
    for _ in 0..3 {
        assert_eq!(session.step(&mut disk, 1 << 22).err(), Some(WriteError::ToolsUndecided));
    }
    assert_eq!(disk.0.len(), before);
    assert!(!disk.0.contains_key(&1), "no primary header");
}

#[test]
fn only_a_copy_done_in_the_very_partition_lands() {
    let mut disk = Disk::default();
    let mut session = held(&image(), &mut disk);
    let tools = session.tools_hold().expect("the hold");
    let list = alloc::vec![9u8; LIST_LEN];
    let undone = copy_at(list.clone(), tools.first, tools.sectors, false);
    let elsewhere = copy_at(list.clone(), tools.first + 8, tools.sectors, true);
    let shorter = copy_at(list.clone(), tools.first, tools.sectors - 8, true);
    for copy in [undone, elsewhere, shorter] {
        assert_eq!(session.land_tools(&copy), Err(WriteError::ToolsUndecided));
        assert!(session.tools_due());
    }
    session.land_tools(&copy_at(list.clone(), tools.first, tools.sectors, true)).expect("lands");
    let at = session.list_job.expect("the list job");
    assert_eq!((session.jobs[at].lba, session.jobs[at].bytes()), (tools.first, &list[..]));
    assert_eq!(session.drop_tools(), Err(WriteError::ToolsUndecided), "no drop once landed");
}

#[test]
fn a_drop_is_refused_off_the_hold() {
    let plan = Plan::with_tools(TOTAL, &image(), StoreImage::empty(), [7; 100]).expect("a plan");
    let mut session = Session::new(plan);
    assert_eq!(session.drop_tools(), Err(WriteError::ToolsUndecided));
    let mut disk = Disk::default();
    let mut session = held(&image(), &mut disk);
    session.drop_tools().expect("drops at the hold");
    assert_eq!(session.plan.layout.tools, None);
    assert_eq!(session.drop_tools(), Err(WriteError::ToolsUndecided), "once");
    assert!(session.step(&mut disk, 1 << 22).is_ok(), "the plan goes down after a drop");
}
