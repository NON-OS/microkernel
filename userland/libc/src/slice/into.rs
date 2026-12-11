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
//! The out-parameter forms: each takes the caller `&mut` where the raw
//! wrapper took a pointer, and returns the result of the call as it did, so a
//! call site moves by changing its name alone.

use super::super::broker::{
    BootFramebufferInfo, DmaImportOut, DmaMapOut, IrqBindOut, IrqPollOut, MmioMapOut, PioGrantOut,
};
use super::super::surface_registry::SurfaceDescriptor;
use super::super::syscall::{
    N_MK_BOOT_FRAMEBUFFER, N_MK_DMA_IMPORT_SURFACE, N_MK_DMA_MAP, N_MK_HV_BACKDOOR,
    N_MK_INPUT_EVENT_WAIT, N_MK_IRQ_BIND, N_MK_IRQ_POLL, N_MK_IRQ_WAIT, N_MK_MMIO_MAP,
    N_MK_PIO_GRANT, N_MK_PIO_READ, N_MK_SURFACE_ATTACH,
};
use super::out::out_into;

pub fn pio_grant_into(d: u64, e: u64, bar: u8, flags: u32, out: &mut PioGrantOut) -> i64 {
    out_into(N_MK_PIO_GRANT, [d, e, bar as u64, flags as u64, 0, 0], 4, out)
}

pub fn pio_read_into(grant: u64, offset: u16, width: u8, out: &mut u32) -> i64 {
    out_into(N_MK_PIO_READ, [grant, offset as u64, width as u64, 0, 0, 0], 3, out)
}

pub fn irq_bind_into(d: u64, e: u64, src: u32, flags: u32, n: u32, out: &mut IrqBindOut) -> i64 {
    out_into(N_MK_IRQ_BIND, [d, e, src as u64, flags as u64, n as u64, 0], 5, out)
}

pub fn irq_poll_into(grant: u64, out: &mut IrqPollOut) -> i64 {
    out_into(N_MK_IRQ_POLL, [grant, 0, 0, 0, 0, 0], 1, out)
}

pub fn irq_wait_into(grant: u64, last_seq: u64, timeout_ms: u64, out_seq: &mut u64) -> i64 {
    out_into(N_MK_IRQ_WAIT, [grant, last_seq, timeout_ms, 0, 0, 0], 3, out_seq)
}

pub fn dma_map_into(d: u64, e: u64, length: u64, flags: u32, out: &mut DmaMapOut) -> i64 {
    out_into(N_MK_DMA_MAP, [d, e, length, flags as u64, 0, 0], 4, out)
}

pub fn dma_import_surface_into(d: u64, e: u64, handle: u64, out: &mut DmaImportOut) -> i64 {
    out_into(N_MK_DMA_IMPORT_SURFACE, [d, e, handle, 0, 0, 0], 3, out)
}

pub fn mmio_map_into(
    d: u64,
    e: u64,
    bar: u32,
    flags: u32,
    offset: u64,
    length: u64,
    out: &mut MmioMapOut,
) -> i64 {
    let bar_flags = ((bar as u64) << 32) | flags as u64;
    out_into(N_MK_MMIO_MAP, [d, e, bar_flags, offset, length, 0], 5, out)
}

pub fn boot_framebuffer_into(device: u64, out: &mut BootFramebufferInfo) -> i64 {
    let len = core::mem::size_of::<BootFramebufferInfo>() as u64;
    out_into(N_MK_BOOT_FRAMEBUFFER, [device, 0, len, 0, 0, 0], 1, out)
}

pub fn hv_backdoor_into(cmd: u32, arg: u32, out: &mut [u32; 4]) -> i64 {
    out_into(N_MK_HV_BACKDOOR, [cmd as u64, arg as u64, 0, 0, 0, 0], 2, out)
}

pub fn surface_attach_into(handle: u64, out: &mut SurfaceDescriptor) -> i64 {
    out_into(N_MK_SURFACE_ATTACH, [handle, 0, 0, 0, 0, 0], 1, out)
}

pub fn input_event_wait_into(last_seq: u64, timeout_ms: u64, out_seq: &mut u64) -> i64 {
    out_into(N_MK_INPUT_EVENT_WAIT, [last_seq, timeout_ms, 0, 0, 0, 0], 2, out_seq)
}
