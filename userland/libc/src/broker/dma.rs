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

//! DMA buffer mapping. Cap requirement: `Dma`.

use super::types::{DmaImportOut, DmaMapOut};
use crate::syscall::{
    call_raw, N_MK_DMA_IMPORT_SURFACE, N_MK_DMA_MAP, N_MK_DMA_UNIMPORT_SURFACE, N_MK_DMA_UNMAP,
};

pub const MK_DMA_MAP_HIGH: u32 = 1 << 0;
/// The device takes only 32-bit DMA addresses (an AHCI HBA without
/// CAP.S64A, for one). The broker hands out frames below 4 GiB or fails
/// the map; it never returns an address the device would truncate. Not
/// together with `MK_DMA_MAP_HIGH`. Without either flag the broker still
/// prefers memory below 4 GiB, but falls back to any.
/// A map whose device address (the IOVA, when a remapping unit confines the
/// device) would still end above 4 GiB fails with -34 (ERANGE).
pub const MK_DMA_MAP_DMA32: u32 = 1 << 1;
/// Map the buffer uncached, for a descriptor ring the device and the driver
/// both write while it runs: no cache flush is needed on either side, as
/// Linux dma_alloc_coherent. Not together with `MK_DMA_MAP_WC`.
pub const MK_DMA_MAP_COHERENT: u32 = 1 << 2;
/// Map the buffer write-combining (uncached where the CPU has no such PAT
/// entry), for data the driver writes whole before it rings the device.
/// Stores may merge and reorder: fence (sfence) before the doorbell.
pub const MK_DMA_MAP_WC: u32 = 1 << 3;
/// The device only reads the buffer (transmit, command data out). Where an
/// IOMMU confines the device the broker maps it read-only, so the device
/// cannot write into it. Not together with `MK_DMA_MAP_FROM_DEVICE`.
pub const MK_DMA_MAP_TO_DEVICE: u32 = 1 << 4;
/// The device only writes the buffer (receive, data in). Where an IOMMU
/// confines the device the broker maps it without read permission, as far
/// as the unit allows. Set neither for a ring both sides use.
pub const MK_DMA_MAP_FROM_DEVICE: u32 = 1 << 5;

#[no_mangle]
pub extern "C" fn mk_dma_map(
    device_id: u64,
    claim_epoch: u64,
    length: u64,
    flags: u32,
    out: *mut DmaMapOut,
) -> i64 {
    // SAFETY: the pointers are those of the caller, passed on as given; this wrapper is
    // not yet unsafe (holes.md H-57). The kernel checks each against this
    // the mappings of the process: a wrong one fails or reaches only this process.
    unsafe { call_raw(N_MK_DMA_MAP, [device_id, claim_epoch, length, flags as u64, out as u64, 0]) }
}

#[no_mangle]
pub extern "C" fn mk_dma_unmap(grant_id: u64) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_DMA_UNMAP, [grant_id, 0, 0, 0, 0, 0]) }
}

/// Lend the claimed device a surface the caller holds attached, read only,
/// for scanout. Needs `Dma` and `GraphicsSurfaceMap`. Refused with -19
/// (ENODEV) when no IOMMU confines the device, -1 (EPERM) when the caller
/// does not hold the claim or the surface attached, -116 (ESTALE) for an
/// old epoch, -28 (ENOSPC) past eight imports, -12 (ENOMEM) when the domain
/// has no room.
#[no_mangle]
pub extern "C" fn mk_dma_import_surface(
    device_id: u64,
    claim_epoch: u64,
    handle: u64,
    out: *mut DmaImportOut,
) -> i64 {
    // SAFETY: the pointers are those of the caller, passed on as given; this wrapper is
    // not yet unsafe (holes.md H-57). The kernel checks each against this
    // the mappings of the process: a wrong one fails or reaches only this process.
    unsafe { call_raw(N_MK_DMA_IMPORT_SURFACE, [device_id, claim_epoch, handle, out as u64, 0, 0]) }
}

/// Give an import back. The device can no longer read the surface when this
/// returns.
#[no_mangle]
pub extern "C" fn mk_dma_unimport_surface(import_id: u64) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_DMA_UNIMPORT_SURFACE, [import_id, 0, 0, 0, 0, 0]) }
}
