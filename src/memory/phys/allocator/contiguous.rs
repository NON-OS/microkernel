// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! `allocate_contiguous` finds a free run of frames (low or `HIGH`),
//! refuses `DMA32` runs that cross 4 GiB, marks and optionally zeroes them;
//! `free_contiguous` returns a run.

use super::super::bitmap;
use super::super::constants::PAGE_SIZE_U64;
use super::super::error::{PhysAllocError, PhysAllocResult};
use super::super::quarantine::Swallowed;
use super::super::types::{AllocFlags, AllocatorState, Frame};
use super::zeroing::zero_frame;

/// The top of the address space a 32-bit DMA descriptor can name (4GB). A DMA
/// allocation whose top crosses this cannot be handed to such a device.
const DMA_CEILING_32BIT: u64 = 0x1_0000_0000;

pub fn allocate_contiguous(
    state: &mut AllocatorState,
    frame_count: usize,
    flags: AllocFlags,
) -> Option<u64> {
    if frame_count == 0 || !state.is_initialized() {
        return None;
    }
    let start = state.frame_start;
    let mut bits = state.bits()?;
    let run_start = if flags.contains(AllocFlags::HIGH) {
        bitmap::find_contiguous_high(&bits, frame_count)?
    } else {
        bitmap::find_contiguous_free(&bits, frame_count)?
    };
    let offset = (run_start as u64).checked_mul(PAGE_SIZE_U64)?;
    let phys_addr = start.checked_add(offset)?;
    // A `DMA32` allocation must be addressable by a device that describes buffers
    // with a 32-bit physical address (Realtek/rtw88 TX buffer descriptors carry a
    // `__le32 dma`). If the run crosses 4GB the descriptor would silently truncate
    // it and the device would DMA the wrong memory, so refuse rather than hand back
    // an untruncatable frame. Checked before the bitmap is claimed so a refusal
    // leaves the allocator untouched. This applies only to `DMA32`, so 64-bit
    // devices and large high surfaces are unaffected.
    if flags.contains(AllocFlags::DMA32) {
        let span = (frame_count as u64).checked_mul(PAGE_SIZE_U64)?;
        if phys_addr.checked_add(span)? > DMA_CEILING_32BIT {
            return None;
        }
    }
    if !bitmap::set_bit_range(&mut bits, run_start, frame_count) {
        return None;
    }
    if flags.contains(AllocFlags::ZERO) {
        for j in 0..frame_count {
            zero_frame(Frame::new(phys_addr + (j as u64 * PAGE_SIZE_U64)));
        }
    }
    Some(phys_addr)
}

pub fn free_contiguous(
    state: &mut AllocatorState,
    phys_addr: u64,
    frame_count: usize,
) -> PhysAllocResult<()> {
    if frame_count == 0 {
        return Ok(());
    }
    if !state.is_initialized() {
        return Err(PhysAllocError::NotInitialized);
    }
    let start = state.frame_start;
    let mut bits = state.bits().ok_or(PhysAllocError::NotInitialized)?;
    if phys_addr < start {
        return Err(PhysAllocError::AddressBelowRange);
    }
    let offset = phys_addr.checked_sub(start).ok_or(PhysAllocError::AddressBelowRange)?;
    if offset % PAGE_SIZE_U64 != 0 {
        return Err(PhysAllocError::AddressNotAligned);
    }
    let start_idx = (offset / PAGE_SIZE_U64) as usize;
    let end_idx = start_idx.checked_add(frame_count).ok_or(PhysAllocError::RangeBeyondManaged)?;
    if end_idx > bits.len() {
        return Err(PhysAllocError::RangeBeyondManaged);
    }
    let allocated = bitmap::is_range_allocated(&bits, start_idx, frame_count);
    if allocated != Some(true) {
        return Err(PhysAllocError::DoubleFree);
    }
    // A device may still read part of it: the whole run stays allocated,
    // its free recorded for the release of a lend to make.
    let f = Swallowed { start: phys_addr, frames: frame_count as u64, run: true, zero: false };
    if super::super::quarantine::swallow(f) {
        return Ok(());
    }
    if !bitmap::clear_bit_range(&mut bits, start_idx, frame_count) {
        return Err(PhysAllocError::RangeBeyondManaged);
    }
    Ok(())
}
