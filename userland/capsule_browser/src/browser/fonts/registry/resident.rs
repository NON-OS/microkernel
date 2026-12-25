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

//! Face bytes held by every tab's fonts together.
//!
//! A page installs up to `MAX_FONTS` faces of up to `MAX_FONT_BYTES`
//! each, and a tab out of view keeps its faces (`tab_scope`), so ten
//! tabs could each hold their own. Every face charges its bytes here as
//! it is made and refunds them as it is dropped, and none is made past
//! `PROCESS_FONT_BYTES`: a face that does not fit draws in the fallback
//! font. The host proofs run tests side by side, so there each thread
//! keeps its own count.

/// Ceiling on the bytes of the faces of every tab in the process.
pub const PROCESS_FONT_BYTES: usize = 16 * 1024 * 1024;

#[cfg(not(feature = "harness"))]
static HELD: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);

#[cfg(feature = "harness")]
std::thread_local!(static HELD: core::cell::Cell<usize> = const { core::cell::Cell::new(0) });

/// Face bytes every tab holds now.
#[cfg(not(feature = "harness"))]
pub fn held() -> usize {
    HELD.load(core::sync::atomic::Ordering::Relaxed)
}

#[cfg(feature = "harness")]
pub fn held() -> usize {
    HELD.with(|h| h.get())
}

#[cfg(not(feature = "harness"))]
fn set(n: usize) {
    HELD.store(n, core::sync::atomic::Ordering::Relaxed);
}

#[cfg(feature = "harness")]
fn set(n: usize) {
    HELD.with(|h| h.set(n));
}

/// Whether `n` more bytes of faces fit beside what every tab holds.
pub fn fits(n: usize) -> bool {
    held().saturating_add(n) <= PROCESS_FONT_BYTES
}

/// A face of `n` bytes was made.
pub(super) fn charge(n: usize) {
    set(held().saturating_add(n));
}

/// A face of `n` bytes was dropped.
pub(super) fn refund(n: usize) {
    set(held().saturating_sub(n));
}
