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

//! The form word of the named start of a tool image (ADR 0006, C1 of the
//! go run page): the fields of the `MkProcSpawn` request the named form is
//! read from, and the one check that makes a bad word EINVAL before any
//! byte of the request is read from user memory. Pure.

/// The bit of `reserved` that selects the named form, its own: release is
/// bit 8 and tool bit 9 (proc_spawn/form.rs), and neither goes beside it.
pub const NAMED_FORM: u32 = 1 << 10;

/// The stdio routes beside the form bits: stdout in bits 0-1, stderr in
/// 2-3, stdin in 4-5 (process/stdio_route), stdin 0 or 1 alone.
const STDIO_BITS: u32 = 0x3f;
const STDIN_SHIFT: u32 = 4;
const STDIN_MAX: u32 = 1;

/// The longest root the manifest field carries, as on the tool form.
pub const ROOT_MAX: u32 = 4096;

/// The longest name the elf field carries on the named form. A go tool
/// name is at most 10 bytes (`addr2line`, `preprofile`); every name of
/// every pack fits (`names_fit`), so a longer one is EINVAL unread.
pub const NAME_MAX: u32 = 32;

/// The fields of the request the form word is read from. On the named form
/// the elf field carries the name of the image, not image bytes: `elf_len`
/// is its length, 1 to `NAME_MAX`, and the call reads no more than that.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Word {
    pub reserved: u32,
    pub cert_len: u32,
    pub manifest_len: u32,
    pub trailer_len: u32,
    pub elf_len: u32,
}

/// Whether the word asks the named form and nothing beside it: the named
/// bit and the stdio routes alone, with a stdin route the routes word
/// gives a meaning (`Routes::from_request`); no certificate, no trailer; a
/// root of 1 to `ROOT_MAX` bytes in the manifest field and a name of 1 to
/// `NAME_MAX` bytes in the elf field. A tool form with no image stays
/// EINVAL by the tool form word alone.
pub fn well_formed(w: Word) -> bool {
    if w.reserved & NAMED_FORM == 0 || w.reserved & !(NAMED_FORM | STDIO_BITS) != 0 {
        return false;
    }
    if (w.reserved & STDIO_BITS) >> STDIN_SHIFT > STDIN_MAX {
        return false;
    }
    if w.cert_len != 0 || w.trailer_len != 0 {
        return false;
    }
    let root = w.manifest_len != 0 && w.manifest_len <= ROOT_MAX;
    root && w.elf_len != 0 && w.elf_len <= NAME_MAX
}
