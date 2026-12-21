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

//! The microkernel syscall dispatcher: per-family handlers for IPC, process,
//! capability, device, IRQ, MMIO, DMA, PIO, data and debug calls, joined by
//! `dispatch_microkernel_syscall`.

mod args;
mod capability;
mod cpu_time;
mod data;
mod debug;
mod device;
mod dma;
mod ipc;
mod irq;
mod memory;
mod mmio;
mod pio;
mod process;
mod route;
mod toolchain;
mod unpack;

pub use route::dispatch_microkernel_syscall;
