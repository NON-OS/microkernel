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
//! The plain reads and writes of a process control block (pcb.rs).

use super::pcb::ProcessControlBlock;
use super::types::{Pid, ProcessState};
use alloc::string::String;
use core::sync::atomic::Ordering;

impl ProcessControlBlock {
    #[inline]
    pub fn pid(&self) -> Pid {
        self.pid
    }
    #[inline]
    pub fn parent_pid(&self) -> Pid {
        self.ppid.load(Ordering::Relaxed)
    }
    #[inline]
    pub fn session_id(&self) -> Pid {
        self.sid.load(Ordering::Relaxed)
    }
    /// Stopped by job control. Read under `state` lock where a decision
    /// to run the process hangs on it (`claim`, `run_on`).
    #[inline]
    pub fn is_stopped(&self) -> bool {
        self.stopped.load(Ordering::Acquire)
    }
    #[inline]
    pub fn thread_group_id(&self) -> Pid {
        self.tgid.load(Ordering::Acquire)
    }
    #[inline]
    pub fn exit_status(&self) -> i32 {
        self.exit_code.load(Ordering::Relaxed)
    }
    #[inline]
    pub fn get_tls_base(&self) -> u64 {
        self.tls_base.load(Ordering::Acquire)
    }
    #[inline]
    pub fn set_tls_base(&self, base: u64) {
        self.tls_base.store(base, Ordering::Release);
    }
    #[inline]
    pub fn name(&self) -> String {
        self.name.lock().clone()
    }
    #[inline]
    pub fn terminate(&self, code: i32) {
        self.exit_code.store(code, Ordering::Relaxed);
        *self.state.lock() = ProcessState::Terminated(code);
    }
}
