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
//! A read at an IOVA the kernel lent: the command names that IOVA and walks
//! it page by page, the buffer of the queue is never written, and an IOVA
//! off a page boundary is refused before anything is submitted.

use super::constants::{DATA_BYTES, PAGE};
use super::model::{io_queue, post};
use crate::admin::Submission;
use crate::completion_tests::entry;
use crate::error::NvmeError;

const LENT: u64 = 0x7_0000_0000;

#[test]
fn the_read_names_the_lent_iova_and_leaves_the_buffer_alone() {
    nonos_libc::set_clock(1_000);
    let (regs, mut io) = (crate::fake::registers(), io_queue());
    post(&io, 0, entry(1, 1, 0, 1));
    assert!(io.read_at(regs, 40, 32, LENT).is_ok());
    // SAFETY: the submission ring of the queue, whose slot 0 the read took.
    let cmd = unsafe { core::ptr::read_volatile(io.sq.user_va() as *const Submission) };
    let named = (cmd.cdw0 & 0xff, cmd.prp1, cmd.prp2, cmd.cdw10, cmd.cdw12);
    assert_eq!(named, (0x02, LENT, io.prp_list.device_addr(), 40, 31), "read 32 blocks at 40");
    for i in 0..(32 * 512u64).div_ceil(PAGE) - 1 {
        // SAFETY: entry `i` of the queue one-page list, below what the read wrote.
        let e = unsafe { core::ptr::read_volatile((io.prp_list.user_va() + i * 8) as *const u64) };
        assert_eq!(e, LENT + PAGE * (i + 1), "entry {i}");
    }
    // SAFETY: the data buffer of the queue, DATA_BYTES of host memory.
    let buf =
        unsafe { core::slice::from_raw_parts(io.data.user_va() as *const u8, DATA_BYTES as usize) };
    assert!(buf.iter().all(|&b| b == 0), "the data never passes through the buffer");
}

#[test]
fn an_iova_off_a_page_boundary_is_refused_before_a_command() {
    let (regs, mut io) = (crate::fake::registers(), io_queue());
    let cid = io.cid;
    for iova in [LENT + 1, LENT + 512, LENT + PAGE - 8] {
        assert_eq!(io.read_at(regs, 0, 1, iova), Err(NvmeError::InvalidTransfer), "{iova:#x}");
    }
    assert_eq!(io.cid, cid, "nothing was submitted");
}

#[test]
fn a_read_at_is_bounded_as_any_read() {
    let (regs, mut io) = (crate::fake::registers(), io_queue());
    let past = (DATA_BYTES / 512) as u32 + 1;
    assert_eq!(io.read_at(regs, 0, past, LENT), Err(NvmeError::InvalidTransfer));
}
