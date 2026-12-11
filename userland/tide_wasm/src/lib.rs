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
//! Tide in a browser tab. The page copies a GGUF file into memory this
//! module gives it (`tide_alloc`), loads it (`tide_load`), sends a user
//! message (`tide_chat`) or token ids (`tide_ids`), then asks for one
//! token at a time (`tide_next`) and its text (`tide_piece`). Every step
//! runs on the class `kernels::best` gives the build, on the calling thread
//! or, in a threaded build, with the workers of `threads` beside it; either
//! way its tokens are the native scalar ones bit for bit.

// The threaded build waits and wakes on an atomic, which only nightly
// exposes; the build itself is nightly (build-std for shared memory).
#![cfg_attr(target_feature = "atomics", feature(stdarch_wasm_atomic_wait))]

mod state;
#[cfg(target_feature = "atomics")]
mod threads;
#[cfg(target_feature = "atomics")]
mod worker;

use state::{with, State};

/// The pool a step runs on: the parked workers in a threaded build.
#[cfg(target_feature = "atomics")]
fn pool() -> &'static dyn tide_engine::pool::Pool {
    &threads::Workers
}

#[cfg(not(target_feature = "atomics"))]
fn pool() -> &'static dyn tide_engine::pool::Pool {
    &tide_engine::pool::Serial
}

/// `len` bytes the caller fills, then hands to `tide_load` or frees.
#[no_mangle]
pub extern "C" fn tide_alloc(len: usize) -> *mut u8 {
    let mut v = std::mem::ManuallyDrop::new(vec![0u8; len]);
    v.as_mut_ptr()
}

/// Loads the model in the `len` bytes at `ptr`, from `tide_alloc(len)`;
/// 0 when it loads, else the step that refused it (`State::load`).
///
/// # Safety
/// `ptr` and `len` are a `tide_alloc` call and its result, not yet freed.
#[no_mangle]
pub unsafe extern "C" fn tide_load(ptr: *mut u8, len: usize) -> i32 {
    // SAFETY: the contract of the caller: `tide_alloc(len)` made this vector.
    let file = unsafe { Vec::from_raw_parts(ptr, len, len) };
    match State::load(file) {
        Ok(s) => (state::set(s), 0).1,
        Err(step) => step,
    }
}

/// Starts a conversation with the `len` bytes of UTF-8 at `ptr` as the
/// user message, in the chat template of the file; the first token, or
/// -1 with no model loaded or text that is not UTF-8.
///
/// # Safety
/// `ptr` reads `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn tide_chat(ptr: *const u8, len: usize) -> i64 {
    // SAFETY: the contract of the caller.
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    let Ok(text) = std::str::from_utf8(bytes) else { return -1 };
    with(|s| s.chat(text)).flatten().map_or(-1, i64::from)
}

/// Starts from the `n` token ids at `ptr`; the first token, or -1.
///
/// # Safety
/// `ptr` reads `n` u32.
#[no_mangle]
pub unsafe extern "C" fn tide_ids(ptr: *const u32, n: usize) -> i64 {
    // SAFETY: the contract of the caller.
    let ids = unsafe { std::slice::from_raw_parts(ptr, n) }.to_vec();
    with(|s| s.start(ids)).flatten().map_or(-1, i64::from)
}

/// The next token, or -1 once the context is full or, in a chat, the
/// model ends its turn.
#[no_mangle]
pub extern "C" fn tide_next() -> i64 {
    with(|s| s.next()).flatten().map_or(-1, i64::from)
}

/// The text of `token` written at `out` (at most `cap` bytes); its length.
///
/// # Safety
/// `out` writes `cap` bytes.
#[no_mangle]
pub unsafe extern "C" fn tide_piece(token: u32, out: *mut u8, cap: usize) -> usize {
    let bytes = with(|s| s.piece(token)).unwrap_or_default();
    let n = bytes.len().min(cap);
    // SAFETY: the contract of the caller, and `n` is at most `cap`.
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, n) };
    n
}
