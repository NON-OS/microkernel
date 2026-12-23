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

//! What a job holds while it runs: the install, with its disk, the
//! verifier once the write is done, the counters the screen shows, and the
//! receipt.

use alloc::boxed::Box;

use nonos_blk_client::TargetDisk;
use nonos_disk::{Install, Receipt, Verifier};

pub enum Phase {
    Writing,
    Verifying(Verifier<'static>),
}

pub struct Job {
    /// Boxed: it holds the whole plan. It stays for the read-back, which
    /// reads through its disk.
    pub install: Box<Install<'static, TargetDisk>>,
    pub phase: Phase,
    pub receipt: Option<Box<Receipt<'static>>>,
    pub done: u64,
    pub total: u64,
    pub started_ms: u64,
    pub write_seconds: u64,
    /// The time of the write, for the [INSTALL] line the records read.
    pub write_ms: u64,
    /// The driver status of the failure that ended the job, if it was one.
    pub status: Option<i32>,
    /// Whether the count is of the toolchain copy, and the time and count
    /// it started at, for its rate.
    pub copying: bool,
    pub count_ms: u64,
    pub count_from: u64,
}

impl Job {
    pub fn writing(install: Install<'static, TargetDisk>, now_ms: u64) -> Job {
        Job {
            total: install.session().total_bytes(),
            install: Box::new(install),
            phase: Phase::Writing,
            receipt: None,
            done: 0,
            started_ms: now_ms,
            write_seconds: 0,
            write_ms: 0,
            status: None,
            copying: false,
            count_ms: now_ms,
            count_from: 0,
        }
    }

    /// Bytes per tick. Two MiB is sixty-four driver requests, which keeps a
    /// frame under the period of the compositor on the slowest path measured
    /// (TCG under a hypervisor) while moving the shipped image in a few
    /// hundred steps.
    pub const BUDGET: usize = 2 << 20;
}
