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

//! The job queue for a plan, in the order it lands:
//!
//! 1. the old tables and the kernel's markers wiped: a write that stops
//!    before 4 leaves nothing the kernel reads as NONOS. One that stops
//!    after the first job alone leaves the old backup table, which firmware
//!    restores; one that stops later and before 6 leaves no table, old or
//!    new. Sector 0 takes the marker of this install (`marker.rs`);
//! 2. the ESP's volume, every byte;
//! 3. the list of the tools partition, the data volume's header ring and
//!    the key header, zeroed;
//! 4. the store, its header sector last: a tools partition is copied or
//!    dropped before it (`tools.rs`), so no copy runs on a disk a kernel
//!    would take by its store;
//! 5. the disk plan;
//! 6. the partition table, backup first, primary header last.
//!
//! The read-back covers 2 to 6. The wipe is overwritten by what follows it.
//! An update queues its own jobs, from `queue_keep`.

use alloc::vec::Vec;

use nonos_disk_map::{PLAN_LBA, STORE_BASE_LBA};

use super::job::Job;
use super::marker::marker;
use super::plan::Plan;
use super::queue_esp::esp_jobs;
use super::queue_keep::keep_queue;
use super::queue_state::{state_jobs, tail_jobs};
use crate::sink::SECTOR_SIZE;

pub struct Queue<'a> {
    pub jobs: Vec<Job<'a>>,
    /// The first job the read-back covers.
    pub kept_from: usize,
    /// The first job of the partition table.
    pub table_from: usize,
    /// The first job held while a tools partition is copied: the store.
    pub tail_from: usize,
    /// The job that zeroes the list of the tools partition.
    pub list_job: Option<usize>,
}

pub fn queue<'a>(plan: &Plan<'a>) -> Queue<'a> {
    if plan.keep {
        return keep_queue(plan);
    }
    let layout = &plan.layout;
    let mut head = alloc::vec![0u8; 2 * SECTOR_SIZE];
    head[..SECTOR_SIZE].copy_from_slice(&marker(&plan.ids));
    let mut jobs = alloc::vec![Job::owned(0, head)];
    for lba in [layout.backup_header_lba, STORE_BASE_LBA, PLAN_LBA] {
        jobs.push(Job::owned(lba, alloc::vec![0u8; SECTOR_SIZE]));
    }
    let kept_from = jobs.len();
    esp_jobs(plan, &mut jobs);
    let list_job = layout.tools.map(|_| jobs.len());
    state_jobs(plan, &mut jobs);
    let tail_from = jobs.len();
    let table_from = tail_jobs(plan, &mut jobs);
    Queue { jobs, kept_from, table_from, tail_from, list_job }
}
