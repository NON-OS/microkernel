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

//! What is taken back from a coprocessor when its session ends, in the one
//! order that is safe: its CPU halted first, then its memory unmapped and
//! freed (`CoprocMemory::stop`), so nothing runs that could still reach it.

use super::asc_cpu::{Cpu, CpuRegs};
use super::coproc_memory::{CoprocMemory, DmaFrames, DmaSpace};
use super::rtkit_session::{Buffers, Named};

/// What a session is given and what its end takes back.
pub trait Hold: Buffers {
    /// How many runs had to be kept because their unmap failed.
    fn release(&mut self) -> usize;
}

/// A coprocessor somebody else started has no CPU to halt.
impl<S: DmaSpace, F: DmaFrames> Hold for CoprocMemory<S, F> {
    fn release(&mut self) -> usize {
        self.stop()
    }
}

/// `held`, with a look at what its end would cover up taken just before it,
/// and with what a buffer at a named address is told by `named`.
pub struct Looked<H> {
    pub held: H,
    pub look: fn(),
    pub named: fn(u8, u64, u64) -> Named,
}

impl<H: Buffers> Buffers for Looked<H> {
    fn give(&mut self, endpoint: u8, bytes: u64, at: Option<u64>) -> Option<u64> {
        self.held.give(endpoint, bytes, at)
    }

    fn named(&mut self, endpoint: u8, bytes: u64, at: u64) -> Named {
        (self.named)(endpoint, bytes, at)
    }
}

impl<H: Hold> Hold for Looked<H> {
    fn release(&mut self) -> usize {
        (self.look)();
        self.held.release()
    }
}

pub struct CpuAndMemory<C: CpuRegs, S: DmaSpace, F: DmaFrames> {
    pub cpu: Cpu<C>,
    pub memory: CoprocMemory<S, F>,
}

impl<C: CpuRegs, S: DmaSpace, F: DmaFrames> Buffers for CpuAndMemory<C, S, F> {
    fn give(&mut self, endpoint: u8, bytes: u64, at: Option<u64>) -> Option<u64> {
        self.memory.give(endpoint, bytes, at)
    }
}

impl<C: CpuRegs, S: DmaSpace, F: DmaFrames> Hold for CpuAndMemory<C, S, F> {
    fn release(&mut self) -> usize {
        self.cpu.halt();
        self.memory.stop()
    }
}
