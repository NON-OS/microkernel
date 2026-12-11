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

/// The state of the thread as it is now.
pub fn fpu_keep() -> Box<FpuState> {
    let mut f = FpuState::new();
    f.save();
    f
}

/// Make `f` the state of the thread.
pub fn fpu_put(f: &FpuState) {
    f.restore();
}

/// The unit of a handler: every register zero, FCW 0x037F, MXCSR 0x1F80.
pub fn fpu_clean() {
    FpuState::init();
}
