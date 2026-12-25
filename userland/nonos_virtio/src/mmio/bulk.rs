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

//! Ranges moved at once: the range is checked against the window once, as
//! one access of its length is, and its bytes then move by volatile
//! accesses of eight bytes where the address allows and of one elsewhere,
//! so the compiler keeps every one, as it does a single `r32` or `w32`. A
//! range outside the window moves nothing. A register window moves a byte
//! at a time, each ordered as `r8` and `w8` order it.

use core::ptr::{read_volatile, write_volatile};

use super::window::Mmio;

const WORD: usize = core::mem::size_of::<u64>();

impl Mmio {
    /// The address of `len` bytes from `off`, None when any lies outside.
    fn span(self, off: usize, len: usize) -> Option<*mut u8> {
        let end = off.checked_add(len)?;
        // SAFETY: off <= end <= len, inside the range `new` was promised.
        (end <= self.len()).then(|| unsafe { self.base().add(off) })
    }

    /// Copy `out.len()` bytes from `off` into `out`. False, copying
    /// nothing, when the range is not all inside the window.
    pub fn read_bytes(self, off: usize, out: &mut [u8]) -> bool {
        let Some(p) = self.span(off, out.len()) else { return false };
        if self.registers {
            out.iter_mut().enumerate().for_each(|(i, b)| *b = self.r8(off + i));
            return true;
        }
        let mut at = 0;
        while at < out.len() {
            // SAFETY: at < out.len(), so p + at lies in the checked span.
            let q = unsafe { p.add(at) };
            if (q as usize).is_multiple_of(WORD) && out.len() - at >= WORD {
                // SAFETY: an aligned word inside the checked span.
                let word = unsafe { read_volatile(q.cast::<u64>()) };
                out[at..at + WORD].copy_from_slice(&word.to_ne_bytes());
                at += WORD;
            } else {
                // SAFETY: one byte inside the checked span.
                out[at] = unsafe { read_volatile(q) };
                at += 1;
            }
        }
        true
    }

    /// Copy `src` to `off`. False, copying nothing, when the range is not
    /// all inside the window.
    pub fn write_bytes(self, off: usize, src: &[u8]) -> bool {
        self.store(off, src.len(), |i| src[i])
    }

    /// Zero `len` bytes from `off`. False, zeroing nothing, when the range
    /// is not all inside the window.
    pub fn zero(self, off: usize, len: usize) -> bool {
        self.store(off, len, |_| 0)
    }

    fn store(self, off: usize, len: usize, byte: impl Fn(usize) -> u8) -> bool {
        let Some(p) = self.span(off, len) else { return false };
        if self.registers {
            (0..len).for_each(|i| self.w8(off + i, byte(i)));
            return true;
        }
        let mut at = 0;
        while at < len {
            // SAFETY: at < len, so p + at lies in the checked span.
            let q = unsafe { p.add(at) };
            if (q as usize).is_multiple_of(WORD) && len - at >= WORD {
                let word = u64::from_ne_bytes(core::array::from_fn(|i| byte(at + i)));
                // SAFETY: an aligned word inside the checked span.
                unsafe { write_volatile(q.cast::<u64>(), word) };
                at += WORD;
            } else {
                // SAFETY: one byte inside the checked span.
                unsafe { write_volatile(q, byte(at)) };
                at += 1;
            }
        }
        true
    }
}
