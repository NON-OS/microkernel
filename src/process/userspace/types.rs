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

use crate::process::nonos_context::CpuContext;
use alloc::boxed::Box;

pub use super::constants::*;
pub use super::fpu::FpuState;
pub use super::frames::{ExecContext, InterruptFrame, UserContext};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ThreadState {
    Ready = 0,
    Running = 1,
    Blocked = 2,
    Sleeping = 3,
    Zombie = 4,
    Stopped = 5,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockReason {
    Io,
    Lock,
    Futex(u64),
    Wait,
    Signal,
    Ipc,
}

#[repr(C, align(4096))]
pub struct KernelStack {
    data: [u8; KERNEL_STACK_SIZE],
}

impl KernelStack {
    pub fn new() -> Box<Self> {
        Box::new(Self { data: [0; KERNEL_STACK_SIZE] })
    }

    pub fn top(&self) -> u64 {
        let ptr = self.data.as_ptr() as u64;
        ptr + KERNEL_STACK_SIZE as u64
    }

    pub fn base(&self) -> u64 {
        self.data.as_ptr() as u64
    }
}

impl Default for KernelStack {
    fn default() -> Self {
        Self { data: [0; KERNEL_STACK_SIZE] }
    }
}

pub struct ThreadControlBlock {
    pub tid: u64,
    pub pid: u64,
    pub name: [u8; 32],
    pub state: ThreadState,
    pub context: CpuContext,
    pub kernel_stack: Box<KernelStack>,
    pub user_stack_top: u64,
    pub user_stack_base: u64,
    pub entry_point: u64,
    pub arg: u64,
    pub exit_code: i32,
    pub block_reason: Option<BlockReason>,
    pub wakeup_time: u64,
    pub fs_base: u64,
    pub gs_base: u64,
    pub kernel_gs_base: u64,
    pub fpu_state: Option<Box<FpuState>>,
    pub signal_mask: u64,
    pub pending_signals: u64,
}

impl ThreadControlBlock {
    pub fn new(tid: u64, pid: u64, entry: u64, user_stack: u64, arg: u64) -> Self {
        let mut tcb = Self {
            tid,
            pid,
            name: [0; 32],
            state: ThreadState::Ready,
            context: CpuContext::new(),
            kernel_stack: KernelStack::new(),
            user_stack_top: user_stack,
            user_stack_base: user_stack.saturating_sub(USER_STACK_SIZE as u64),
            entry_point: entry,
            arg,
            exit_code: 0,
            block_reason: None,
            wakeup_time: 0,
            fs_base: 0,
            gs_base: 0,
            kernel_gs_base: 0,
            fpu_state: None,
            signal_mask: 0,
            pending_signals: 0,
        };

        tcb.context.prepare_user_entry(
            entry,
            user_stack,
            USER_CS as u64,
            USER_DS as u64,
            USER_RFLAGS,
        );

        tcb.context.r15 = arg;

        tcb
    }

    pub fn name(&self) -> &str {
        let len = self.name.iter().position(|&c| c == 0).unwrap_or(32);
        core::str::from_utf8(&self.name[..len]).unwrap_or("unknown")
    }
}
