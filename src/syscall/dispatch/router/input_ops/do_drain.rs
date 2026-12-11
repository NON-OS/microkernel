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

use super::consts::{EFAULT, EINVAL, FIRST_INPUT_DRAIN, MAX_DRAIN};
use crate::kernel_core::surface_registry::{drain_input, InputEvent};
use crate::syscall::dispatch::util::errno;
use crate::syscall::SyscallResult;
use crate::usercopy::{copy_to_user, validate_user_write};

/// The fields of InputEvent fill its 32 bytes exactly: no padding byte is ever
/// copied out to userland.
const _: () = assert!(
    core::mem::size_of::<InputEvent>() == 2 + 2 + 4 + 4 * 4 + 8
);

pub(super) fn do_drain(out_ptr: u64, max_events: u64) -> SyscallResult {
    if out_ptr == 0 || max_events == 0 {
        return errno(EINVAL);
    }
    let cap = core::cmp::min(max_events as usize, MAX_DRAIN);
    /*
     * The ring is drained for good, so the buffer is checked for the most a
     * drain can write before anything is taken: a bad one is EFAULT with the
     * events left for the next call, not keystrokes consumed and dropped.
     */
    if validate_user_write(out_ptr, cap * core::mem::size_of::<InputEvent>()).is_err() {
        return errno(EFAULT);
    }
    let mut scratch = [InputEvent::default(); MAX_DRAIN];
    let n = drain_input(&mut scratch[..cap]);
    if n == 0 {
        return SyscallResult::success_audited(0);
    }
    if option_env!("NONOS_FBCONSOLE").is_some() {
        crate::interrupts::timer::heartbeat::input_drain_blip();
    }
    let bytes = n * core::mem::size_of::<InputEvent>();
    // SAFETY: `scratch` holds MAX_DRAIN events and
    // n <= cap <= MAX_DRAIN, so the n events' bytes lie inside it;
    // InputEvent is repr(C) with no padding (asserted at compile time below), so every
    // byte read is an initialised field byte.
    let src = unsafe { core::slice::from_raw_parts(scratch.as_ptr() as *const u8, bytes) };
    let copied = copy_to_user(out_ptr, src);
    // The keystrokes leave no copy on this kernel stack.
    for e in scratch[..n].iter_mut() {
        // SAFETY: `e` is a valid, aligned, exclusive
        // reference; volatile so the wipe of a dead buffer is kept.
        unsafe { core::ptr::write_volatile(e, InputEvent::default()) };
    }
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    if copied.is_err() {
        return errno(EFAULT);
    }
    crate::sys::bench::mark_once(&FIRST_INPUT_DRAIN, b"input_drain_first");
    SyscallResult::success_audited(n as i64)
}
