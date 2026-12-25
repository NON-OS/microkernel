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

//! A volume's name as a person would read it beside the drive: the label
//! the tool that formatted it wrote, with padding cut. A label that is
//! blank, the "NO NAME" FAT tools write when given none, or one holding a
//! control character is no name at all, so the caller shows its own word.

use alloc::string::String;

/// The longest label any of these volumes holds is 32 UTF-16 units (NTFS
/// allows more, but no tool writes them); one longer is cut.
const MOST: usize = 32;

pub(crate) fn clean(raw: String) -> Option<String> {
    let name = raw.trim_matches(|c: char| c == ' ' || c == '\0');
    if name.is_empty() || name == "NO NAME" || name.chars().any(char::is_control) {
        return None;
    }
    Some(name.chars().take(MOST).collect())
}

/// A label stored as single bytes (FAT): ASCII only, since the code page
/// of the rest is not known.
pub(crate) fn from_bytes(raw: &[u8]) -> Option<String> {
    if !raw.is_ascii() {
        return None;
    }
    clean(raw.iter().map(|&b| b as char).collect())
}

/// A label stored as UTF-16LE (exFAT, NTFS); a broken pair is no name.
pub(crate) fn from_utf16(raw: &[u8]) -> Option<String> {
    let units = raw.chunks_exact(2).map(|p| u16::from_le_bytes([p[0], p[1]]));
    clean(char::decode_utf16(units).collect::<Result<String, _>>().ok()?)
}

/// A label stored as UTF-8 (ext4), up to its first NUL.
pub(crate) fn from_utf8(raw: &[u8]) -> Option<String> {
    let end = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
    clean(String::from(core::str::from_utf8(&raw[..end]).ok()?))
}
