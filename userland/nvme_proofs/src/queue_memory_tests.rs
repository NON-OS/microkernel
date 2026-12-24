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

//! A machine with too little memory free: the kernel refuses the grant for
//! a queue. The admin queues are taken one grant after another, and a
//! refusal at any of them ends the allocation with BrokerCallFailed, no
//! panic, and one plain line saying the memory was refused and the disk is
//! not used. A grant refused for any other reason says nothing more, and
//! the I/O queues are said the same way.

use crate::admin::AdminQueue;
use crate::dma::refused::said;
use crate::error::NvmeError;
use nonos_libc::{grants_run_out_after, logged, skew_grants};

const LINE: &str = "the kernel refused the memory for the disk's admin queues; too little memory is free, so the disk is not used";

fn refused_lines() -> usize {
    logged().iter().filter(|l| l.contains("the kernel refused the memory")).count()
}

#[test]
fn a_refusal_at_each_admin_grant_ends_the_allocation_with_one_plain_line() {
    // Submission, completion and identify: refused first, second, third.
    for granted in 0..3 {
        let before = refused_lines();
        grants_run_out_after(granted);
        let r = said(AdminQueue::allocate(7, 1), b"admin queues");
        assert!(matches!(r, Err(NvmeError::BrokerCallFailed)), "after {granted} grants");
        assert_eq!(refused_lines(), before + 1, "after {granted} grants: {:?}", logged());
        assert!(logged().iter().any(|l| l.contains(LINE)), "{:?}", logged());
    }
    grants_run_out_after(u32::MAX);
    assert!(said(AdminQueue::allocate(7, 1), b"admin queues").is_ok(), "granted, it allocates");
}

#[test]
fn a_grant_short_for_another_reason_says_nothing_more() {
    grants_run_out_after(u32::MAX);
    let before = refused_lines();
    skew_grants(4096, 0);
    let r = said(AdminQueue::allocate(7, 1), b"admin queues");
    skew_grants(0, 0);
    assert!(matches!(r, Err(NvmeError::DmaGrantShort)));
    assert_eq!(refused_lines(), before);
}

#[test]
fn both_queue_allocations_are_said_through_it() {
    let start = include_str!("../../capsule_driver_nvme/src/setup/sequence/start.rs");
    assert!(start.contains("crate::dma::refused::said(admin, b\"admin queues\")?;"));
    let io = include_str!("../../capsule_driver_nvme/src/nvm/setup.rs");
    assert!(io.contains("crate::dma::refused::said(io, b\"I/O queues\")?;"));
    let prefix = b"[nvme] ".len();
    assert!(prefix + LINE.len() < 160, "a line is cut at 160 bytes");
}
