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

//! The FPU state of a guest thread across a signal handler (process::foreign
//! signal_fpu): XSAVE, or FXSAVE, of the live unit.

use alloc::boxed::Box;

use crate::process::userspace::types::FpuState;

/// The state kept: the XSAVE area.
pub type GuestFpu = FpuState;

/// The state a thread redirect keeps: the same area, as nothing beside it
/// is per thread here.
pub type HeldFpu = FpuState;

/// The state of the thread as it is now.
pub fn fpu_keep() -> Box<FpuState> {
    let mut f = FpuState::new();
    f.save();
    f
}

/// A zeroed area to keep a state in later, made where allocating may
/// happen; None when memory is short, so the caller can refuse.
pub fn fpu_blank() -> Option<Box<FpuState>> {
    let layout = core::alloc::Layout::new::<FpuState>();
    // SAFETY: FpuState has a nonzero size, so the layout is a valid request.
    let p = unsafe { alloc::alloc::alloc_zeroed(layout) }.cast::<FpuState>();
    // SAFETY: a non-null `p` is a block from the global allocator with
    // FpuState layout, and all zeros is a valid FpuState (plain bytes, a
    // clear XSAVE header), so the Box owns a valid value.
    (!p.is_null()).then(|| unsafe { Box::from_raw(p) })
}

/// The state of the thread as it is now, into `f`: no allocation, for the timer
/// the path of the tick.
pub fn fpu_keep_into(f: &mut FpuState) {
    f.save();
}

/// Make `f` the state of the thread.
pub fn fpu_put(f: &FpuState) {
    f.restore();
}

/// A redirect op 2: the kept state back, as `fpu_put` puts it.
pub fn fpu_give_back(f: &mut FpuState) {
    f.restore();
}

/// The unit of a handler: every register zero, FCW 0x037F, MXCSR 0x1F80.
pub fn fpu_clean() {
    FpuState::init();
}
