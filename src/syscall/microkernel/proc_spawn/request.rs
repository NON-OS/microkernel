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

//! The request `MkProcSpawn` reads from the caller. The layout is the
//! capsule load without its broker field: a spawned child is always the
//! caller, so there is no pid to attribute it to. `reserved` carries
//! the child stdout route in bits 0-1 and its stdin route in bits 4-5
//! (process::stdio_route), `RELEASE_FORM` in bit 8 and `TOOL_FORM` in bit
//! 9 (form.rs); the rest must be zero, so a later field can be given a
//! meaning without a new call.
//!
//! `cert_len == 0` selects the local form: a program this machine built
//! (security::local_build). It has no certificate and no manifest; the
//! trailer is the tag of this machine over the image and `requested_caps`, and
//! the manifest field carries instead the file root of the child, an absolute
//! path inside the caller, as UTF-8 of 1 to 4096 bytes.
//!
//! `cert_len`, `manifest_len` and `trailer_len` all 0 select the copy form
//! (copy.rs): the program of the caller again, from its ELF alone, with
//! `requested_caps` 0.
//!
//! `RELEASE_FORM` set in `reserved`, with `cert_len == 0`, selects the
//! release form: a program built on another machine. The manifest field
//! carries the file root as for the local form, the trailer is its v5 path
//! at slot 0, and `requested_caps` must be exactly the caps of the release
//! root the person enrolled for it.

/// The bit of `reserved` that selects the release form; the stdio routes
/// keep bits 0 to 5 and `TOOL_FORM` (form.rs) bit 9.
pub(super) const RELEASE_FORM: u32 = 1 << 8;

crate::plain_struct! {
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub(super) struct ProcSpawnRequest {
        pub elf_ptr: u64,
        pub cert_ptr: u64,
        pub manifest_ptr: u64,
        pub trailer_ptr: u64,
        pub requested_caps: u64,
        pub args_ptr: u64,
        pub elf_len: u32,
        pub cert_len: u32,
        pub manifest_len: u32,
        pub trailer_len: u32,
        pub args_len: u32,
        pub reserved: u32,
    }
}
