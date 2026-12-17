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

//! The tool form bit of the word `MkProcSpawn` reads (ADR 0006, the form
//! word of the start page). A tool form carries the asked root in its
//! manifest field, as the local form does, and no certificate and no
//! trailer. A request that sets the bit beside the release form, a
//! certificate or a trailer, with no manifest or one past the 4096 bytes
//! of a root, or with no image, is no form at all: with
//! `manifest_len == 0` and `trailer_len == 0` it would reach the copy
//! branch of mod.rs. Nothing here reads user memory or the process table,
//! so a refusal comes before any hold, copy or start, and before the start
//! rule of tool.rs.

/// The bit of `reserved` that selects the tool form, beside the release
/// form at bit 8; the stdio routes keep bits 0 to 5.
pub(super) const TOOL_FORM: u32 = 1 << 9;

/// The longest root the manifest field carries, on the tool form and on
/// the local and release forms (local.rs), which read this one bound.
pub(super) const ROOT_MAX: u32 = 4096;

/// Whether `reserved` asks the tool form: `Some(false)` with the bit clear,
/// `Some(true)` for a well-formed tool form, `None` (EINVAL) for the bit
/// with `release`, a certificate, a trailer, no manifest, a manifest
/// past `ROOT_MAX`, or no image.
pub(super) fn tool_form(
    reserved: u32,
    release: bool,
    cert_len: u32,
    manifest_len: u32,
    trailer_len: u32,
    elf_len: u32,
) -> Option<bool> {
    if reserved & TOOL_FORM == 0 {
        return Some(false);
    }
    if release || cert_len != 0 || trailer_len != 0 {
        return None;
    }
    if manifest_len == 0 || manifest_len > ROOT_MAX || elf_len == 0 {
        return None;
    }
    Some(true)
}

/// The bit of `reserved` that selects the release form (its fields: request.rs).
pub(super) const RELEASE_FORM: u32 = 1 << 8;

/// The word of the tool form alone that takes no console grant and no
/// FileSystem for the child (ADR 0006, the children page). On any other
/// form it stays in the routes word, which refuses it.
pub(super) const NO_GRANT: u32 = 1 << 11;

/// The word the stdio routes are read from (process::stdio_route): the
/// request word without the release and the tool form bits, and without
/// `NO_GRANT` on the tool form, every other bit kept, so one no form claims
/// is EINVAL. The named bit of ADR 0006
/// (C1, go run page) is `NamedForm`: its start rule answers first.
pub(super) fn routes_word(reserved: u32) -> Result<u32, NamedForm> {
    if reserved & crate::security::local_build::named_word::NAMED_FORM != 0 {
        return Err(NamedForm);
    }
    let no_grant = if reserved & TOOL_FORM != 0 { NO_GRANT } else { 0 };
    Ok(reserved & !(RELEASE_FORM | TOOL_FORM | no_grant))
}

/// A request that sets the named bit, with any word beside it: answered
/// EPERM (tool.rs) before its routes, as the start rule answers it first
/// on every word; unit 8 asks the named rule in its place.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct NamedForm;
