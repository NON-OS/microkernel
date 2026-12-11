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

//! Capsule pieces linked into the kernel. The link places each piece in its
//! own input section `.nonos.capsule.<stem>.<piece>` at the end of `.rodata`
//! (linker.ld), between `__nonos_capsule_<stem>_<piece>_start` and `_end`,
//! and the run of them between `__nonos_capsules_start` and `_end`. Each
//! the symbols of the piece are strong undefined references here, so a kernel linked
//! without a piece fails to link, naming it. A slice of a piece is made only
//! in `Blob::bytes`, after `span` has held its symbols to the bounds of the run.

mod span;

use core::ops::Deref;

pub use span::{span, BlobFault};

unsafe extern "C" {
    static __nonos_capsules_start: u8;
    static __nonos_capsules_end: u8;
}

/// One linked piece: its link symbols' addresses and the name a refusal says.
pub struct Blob {
    start: *const u8,
    end: *const u8,
    name: &'static str,
}

// SAFETY: a Blob holds two addresses into the read-only capsules section and
// a name; nothing is ever written through them, so sharing them is sound.
unsafe impl Sync for Blob {}

impl Blob {
    pub const fn new(start: *const u8, end: *const u8, name: &'static str) -> Self {
        Self { start, end, name }
    }

    /// The bytes of the piece, once its bounds hold; a boot stop naming the piece
    /// when they do not.
    pub fn bytes(&self) -> &'static [u8] {
        let lo = core::ptr::addr_of!(__nonos_capsules_start).addr();
        let hi = core::ptr::addr_of!(__nonos_capsules_end).addr();
        match span(self.start.addr(), self.end.addr(), lo, hi) {
            // SAFETY: four facts. start and end bound one input section, the
            // piece, checked just now to lie inside the capsules' run
            // with start < end and len = end - start. That run is in the
            // kernel read-only PT_LOAD (R, not W or X; the build read-back
            // asserts it), mapped for the lifetime of the kernel, and nothing ever
            // writes it. So the bytes are valid, u8-aligned and immutable.
            Ok(len) => unsafe { core::slice::from_raw_parts(self.start, len) },
            Err(fault) => {
                panic!("capsule piece {} is not in .nonos.capsules: {:?}", self.name, fault)
            }
        }
    }
}

impl Deref for Blob {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        self.bytes()
    }
}

/// The linked piece `$piece` of `$stem`, as a `&'static Blob`.
#[macro_export]
macro_rules! capsule_link {
    ($stem:literal, $piece:literal) => {{
        unsafe extern "C" {
            #[link_name = concat!("__nonos_capsule_", $stem, "_", $piece, "_start")]
            static START: u8;
            #[link_name = concat!("__nonos_capsule_", $stem, "_", $piece, "_end")]
            static END: u8;
        }
        &$crate::kernel_core::capsule_blobs::Blob::new(
            core::ptr::addr_of!(START),
            core::ptr::addr_of!(END),
            concat!($stem, " ", $piece),
        )
    }};
}
