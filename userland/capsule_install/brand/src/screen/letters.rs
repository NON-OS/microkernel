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

//! Typed text in the letters it is drawn with. It may be a passphrase shown
//! on request, so there is one copy of it, wiped before it is given back.

use alloc::string::String;
use core::sync::atomic::{compiler_fence, Ordering};

pub struct Letters(String);

impl Letters {
    /// `typed` is Latin-1; no letter of it takes more than two bytes, so the
    /// copy never moves and leaves no other behind.
    pub fn of(typed: &[u8]) -> Self {
        let mut s = String::with_capacity(2 * typed.len());
        typed.iter().for_each(|&b| s.push(b as char));
        Self(s)
    }

    /// The end of it, as much as `fits` takes.
    pub fn end(&self, fits: impl Fn(&str) -> bool) -> &str {
        let starts = self.0.char_indices().map(|(at, _)| &self.0[at..]);
        starts.into_iter().find(|s| fits(s)).unwrap_or("")
    }
}

impl Drop for Letters {
    fn drop(&mut self) {
        for b in core::mem::take(&mut self.0).into_bytes().iter_mut() {
            // SAFETY: `b` is a valid, aligned and exclusive reference.
            unsafe { core::ptr::write_volatile(b, 0) };
        }
        compiler_fence(Ordering::SeqCst);
    }
}
