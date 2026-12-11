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
//! The grant of the broker calls, each grant returned by value.

use super::super::broker::{
    BootFramebufferInfo, DeviceRecord, DmaImportOut, DmaMapOut, IrqBindOut, IrqPollOut, MmioMapOut,
    PioGrantOut,
};
use super::super::syscall::{
    call_raw, N_MK_BOOT_FRAMEBUFFER, N_MK_DEVICE_LIST, N_MK_DMA_IMPORT_SURFACE, N_MK_DMA_MAP,
    N_MK_IRQ_BIND, N_MK_IRQ_POLL, N_MK_IRQ_WAIT, N_MK_MMIO_MAP, N_MK_PIO_GRANT, N_MK_PIO_READ,
};
use super::out::{out_value, Plain};

// SAFETY: each is repr(C) of integer fields and integer arrays only, padding
// spelled out as fields (types/*.rs), so every bit pattern is a value.
unsafe impl Plain for PioGrantOut {}
// SAFETY: two u64 fields, as types/irq.rs lays them out.
unsafe impl Plain for IrqBindOut {}
// SAFETY: two u64 fields, as types/irq.rs lays them out.
unsafe impl Plain for IrqPollOut {}
// SAFETY: four u64 fields, as types/dma.rs lays them out.
unsafe impl Plain for DmaMapOut {}
// SAFETY: three u64 fields, as types/dma.rs lays them out.
unsafe impl Plain for DmaImportOut {}
// SAFETY: three u64 fields, as types/mmio.rs lays them out.
unsafe impl Plain for MmioMapOut {}
// SAFETY: six u32 fields, as types/framebuffer.rs lays them out.
unsafe impl Plain for BootFramebufferInfo {}

/// A port-IO grant on bar `bar` of a claimed device.
pub fn pio_grant(device: u64, epoch: u64, bar: u8, flags: u32) -> Result<PioGrantOut, i64> {
    out_value(N_MK_PIO_GRANT, [device, epoch, bar as u64, flags as u64, 0, 0], 4)
}

/// One port read of `width` bytes at `offset` in a grant.
pub fn pio_read(grant: u64, offset: u16, width: u8) -> Result<u32, i64> {
    out_value(N_MK_PIO_READ, [grant, offset as u64, width as u64, 0, 0, 0], 3)
}

/// Bind `count` vectors (or the line) of a claimed device.
pub fn irq_bind(
    device: u64,
    epoch: u64,
    src: u32,
    flags: u32,
    count: u32,
) -> Result<IrqBindOut, i64> {
    out_value(N_MK_IRQ_BIND, [device, epoch, src as u64, flags as u64, count as u64, 0], 5)
}

/// The sequence and overflow of the interrupts of a grant.
pub fn irq_poll(grant: u64) -> Result<IrqPollOut, i64> {
    out_value(N_MK_IRQ_POLL, [grant, 0, 0, 0, 0, 0], 1)
}

/// Wait up to `timeout_ms` past `last_seq`: the result and the sequence.
pub fn irq_wait(grant: u64, last_seq: u64, timeout_ms: u64) -> (i64, u64) {
    let mut seq = 0u64;
    let args = [grant, last_seq, timeout_ms, &mut seq as *mut u64 as u64, 0, 0];
    // SAFETY: the one pointer is to `seq`, a local u64 the kernel writes once.
    let rc = unsafe { call_raw(N_MK_IRQ_WAIT, args) };
    (rc, seq)
}

/// A fresh DMA buffer of `length` bytes for a claimed device.
pub fn dma_map(device: u64, epoch: u64, length: u64, flags: u32) -> Result<DmaMapOut, i64> {
    out_value(N_MK_DMA_MAP, [device, epoch, length, flags as u64, 0, 0], 4)
}

/// The surface `handle` lent to a claimed device.
pub fn dma_import_surface(device: u64, epoch: u64, handle: u64) -> Result<DmaImportOut, i64> {
    out_value(N_MK_DMA_IMPORT_SURFACE, [device, epoch, handle, 0, 0, 0], 3)
}

/// Bar `bar` of a claimed device mapped from `offset` for `length` bytes.
pub fn mmio_map(
    device: u64,
    epoch: u64,
    bar: u32,
    flags: u32,
    offset: u64,
    length: u64,
) -> Result<MmioMapOut, i64> {
    let bar_flags = ((bar as u64) << 32) | flags as u64;
    out_value(N_MK_MMIO_MAP, [device, epoch, bar_flags, offset, length, 0], 5)
}

/// The device records of `class`, at most `out.len()` of them.
pub fn device_list(class: u32, out: &mut [DeviceRecord]) -> i64 {
    let args = [class as u64, out.as_mut_ptr() as u64, out.len() as u64, 0, 0, 0];
    // SAFETY: the kernel writes at most `out.len()` records into `out`, which
    // this call borrows mutably for its whole length; a DeviceRecord is
    // integers and integer arrays only, so any bytes written are a value.
    unsafe { call_raw(N_MK_DEVICE_LIST, args) }
}

/// The mode of the boot framebuffer, for the holder of the claim.
pub fn boot_framebuffer(device: u64) -> Result<BootFramebufferInfo, i64> {
    let len = core::mem::size_of::<BootFramebufferInfo>() as u64;
    out_value(N_MK_BOOT_FRAMEBUFFER, [device, 0, len, 0, 0, 0], 1)
}
