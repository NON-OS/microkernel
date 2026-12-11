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

//! What a `T` must be to cross the typed accessors: `Plain`. A value read
//! from userland becomes a `T` by its bytes, and a value written to userland
//! is copied out byte for byte, so `T` must take any bit pattern and have no
//! padding: a padding byte is uninitialised, and copying it out would hand
//! kernel stack contents to the process.

/// A type every byte of which is an initialised field byte, and for which
/// every bit pattern is a valid value: no padding, no niche, no reference.
///
/// # Safety
///
/// Implement it only for such a type. For a struct, pair the impl with a
/// compile-time assertion that its size is the sum of its fields' sizes
/// (`plain!` does), so a field added later that opens padding stops the build.
pub unsafe trait Plain: Copy {}

macro_rules! plain_ints {
    ($($t:ty),*) => { $(
        // SAFETY: a primitive integer has no padding, and every bit pattern
        // of its size is one of its values.
        unsafe impl Plain for $t {}
    )* };
}
plain_ints!(u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize);

// SAFETY: an array is its elements back to back with no padding between
// them, and its elements are Plain.
unsafe impl<T: Plain, const N: usize> Plain for [T; N] {}

/// `plain!(Type: field_type, field_type, ...)`: implements `Plain` for a
/// struct whose fields are all `Plain`, and fails the build unless its size
/// is the sum of those fields' sizes, so it has no padding.
#[macro_export]
macro_rules! plain {
    ($t:ty : $($f:ty),+ $(,)?) => {
        const _: () = assert!(core::mem::size_of::<$t>() == 0 $(+ core::mem::size_of::<$f>())+);
        const _: fn() = || {
            fn field<F: $crate::usercopy::Plain>() {}
            $(field::<$f>();)+
        };
        // SAFETY: every field is Plain and the assertion above proves the
        // fields fill the struct with no padding.
        unsafe impl $crate::usercopy::Plain for $t {}
    };
}

/// A struct crossing the typed user copies, written once:
/// `plain_struct! { #[repr(C)] pub struct T { pub a: u32, pub b: u32 } }`
/// defines it and implements `Plain` through `plain!` with the field types
/// taken from that same definition, so the list checked cannot drift from
/// the struct: a field added, or retyped to `bool`, is checked as written.
#[macro_export]
macro_rules! plain_struct {
    (
        $(#[$m:meta])*
        $vis:vis struct $name:ident {
            $($(#[$fm:meta])* $fvis:vis $f:ident : $t:ty),+ $(,)?
        }
    ) => {
        $(#[$m])*
        $vis struct $name {
            $($(#[$fm])* $fvis $f: $t),+
        }
        $crate::plain!($name: $($t),+);
    };
}
