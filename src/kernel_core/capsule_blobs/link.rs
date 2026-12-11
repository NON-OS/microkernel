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

//! `capsule_link!`: the strong extern statics naming one piece link
//! symbols, and the `Blob` over them.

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
