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
//! The surface and input calls over references and slices, with the
//! descriptor the kernel fills returned by value.

use super::super::surface_registry::{InputEvent, SurfaceDescriptor};
use super::super::syscall::{
    call_raw, N_MK_INPUT_EVENT_DRAIN, N_MK_INPUT_EVENT_POST, N_MK_INPUT_EVENT_WAIT,
    N_MK_SURFACE_ATTACH, N_MK_SURFACE_REGISTER,
};
use super::out::{out_value, Plain};

// SAFETY: SurfaceDescriptor is repr(C) of u32 and u64 fields only, laid out
// by abi/wire.toml with no implicit padding; every bit pattern is a value.
unsafe impl Plain for SurfaceDescriptor {}
// SAFETY: InputEvent is repr(C) of u16, u32, i32 and u64 fields only, laid
// out by abi/wire.toml with no implicit padding; every bit pattern is a value.
unsafe impl Plain for InputEvent {}

/// Map the surface `handle` names, and its descriptor.
pub fn surface_attach(handle: u64) -> Result<SurfaceDescriptor, i64> {
    out_value(N_MK_SURFACE_ATTACH, [handle, 0, 0, 0, 0, 0], 1)
}

/// Register the surface `desc` describes.
pub fn surface_register(desc: &SurfaceDescriptor) -> i64 {
    // SAFETY: the kernel reads one SurfaceDescriptor at `desc`, a reference
    // held for the call.
    unsafe { call_raw(N_MK_SURFACE_REGISTER, [desc as *const _ as u64, 0, 0, 0, 0, 0]) }
}

/// Wait up to `timeout_ms` for an input event past `last_seq`: the call
/// result and the sequence the kernel reached.
pub fn input_event_wait(last_seq: u64, timeout_ms: u64) -> (i64, u64) {
    let mut seq = 0u64;
    let args = [last_seq, timeout_ms, &mut seq as *mut u64 as u64, 0, 0, 0];
    // SAFETY: the one pointer is to `seq`, a local u64 the kernel writes once.
    let rc = unsafe { call_raw(N_MK_INPUT_EVENT_WAIT, args) };
    (rc, seq)
}

/// Post one input event.
pub fn input_event_post(ev: &InputEvent) -> i64 {
    // SAFETY: the kernel reads one InputEvent at `ev`, a reference held for
    // the call.
    unsafe { call_raw(N_MK_INPUT_EVENT_POST, [ev as *const _ as u64, 0, 0, 0, 0, 0]) }
}

/// Drain pending input events into `out`, at most `out.len()` of them.
pub fn input_event_drain(out: &mut [InputEvent]) -> i64 {
    let args = [out.as_mut_ptr() as u64, out.len() as u64, 0, 0, 0, 0];
    // SAFETY: the kernel writes at most `out.len()` events into `out`, which
    // this call borrows mutably for its whole length.
    unsafe { call_raw(N_MK_INPUT_EVENT_DRAIN, args) }
}
