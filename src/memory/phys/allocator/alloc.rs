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

use super::super::constants::PAGE_SIZE_U64;
use super::super::error::{PhysAllocError, PhysAllocResult};
use super::super::types::{AllocFlags, AllocatorState, Frame};
use super::super::quarantine::Swallowed;
use super::zeroing::zero_frame;

pub fn allocate_frame(state: &mut AllocatorState, flags: AllocFlags) -> Option<Frame> {
    let (start, hint) = (state.frame_start, state.next_hint as usize);
    let mut bits = state.bits()?;
    let total = bits.len();
    let found = if flags.contains(AllocFlags::HIGH) {
        (0..total).rev().find(|&i| !bits.test(i))
    } else {
        (0..total).map(|offset| (hint % total + offset) % total).find(|&i| !bits.test(i))
    }?;
    bits.set(found);
    state.next_hint = if flags.contains(AllocFlags::HIGH) {
        found.saturating_sub(1) as u64
    } else {
        (found.saturating_add(1) % total) as u64
    };
    let frame = Frame::new(start.wrapping_add((found as u64).wrapping_mul(PAGE_SIZE_U64)));
    if flags.contains(AllocFlags::ZERO) {
        zero_frame(frame);
    }
    Some(frame)
}

pub fn deallocate_frame(state: &mut AllocatorState, frame: Frame) -> PhysAllocResult<()> {
    deallocate_checked(state, frame, false)
}

/// `deallocate_frame`, zeroing the frame once it is known to be this
//those of / allocator, allocated and out of quarantine, and before it is free
/// (NKA-2026-138). Zeroed first, a double free cleared a frame its new
/// owner was using, and a quarantined one a device still read.
pub fn deallocate_frame_zeroed(state: &mut AllocatorState, frame: Frame) -> PhysAllocResult<()> {
    deallocate_checked(state, frame, true)
}

fn deallocate_checked(state: &mut AllocatorState, frame: Frame, zero: bool) -> PhysAllocResult<()> {
    if !state.is_initialized() {
        return Err(PhysAllocError::NotInitialized);
    }
    let start = state.frame_start;
    let mut bits = state.bits().ok_or(PhysAllocError::NotInitialized)?;
    if frame.addr() < start {
        return Err(PhysAllocError::AddressBelowRange);
    }
    let offset = frame.addr().saturating_sub(start);
    if offset % PAGE_SIZE_U64 != 0 {
        return Err(PhysAllocError::AddressNotAligned);
    }
    let idx = (offset / PAGE_SIZE_U64) as usize;
    if idx >= bits.len() {
        return Err(PhysAllocError::AddressAboveRange);
    }
    if !bits.test(idx) {
        return Err(PhysAllocError::DoubleFree);
    }
    // A device may still read it: it stays allocated, its free recorded
    // for the release of a lend to make (quarantine::release_lent).
    let f = Swallowed { start: frame.addr(), frames: 1, run: false, zero };
    if super::super::quarantine::swallow(f) {
        return Ok(());
    }
    if zero {
        zero_frame(frame);
    }
    bits.clear(idx);
    Ok(())
}
