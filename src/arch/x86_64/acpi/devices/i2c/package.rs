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

//! One AML package as the device walk reads it: its length fits inside the
//! enclosing object and its name is a well-formed NameString.

use super::names::is_name_seg;
use crate::arch::x86_64::acpi::aml::scan::{read_pkg_length, skip_name_string};

pub(super) const EXT_OP_PREFIX: u8 = 0x5B;
pub(super) const DEVICE_OP: u8 = 0x82;

/// Validate a NameString spanning `bytes`: optional root or parent prefixes,
/// then one NameSeg, a dual or a multi name path, every segment well formed.
fn valid_name_string(bytes: &[u8]) -> bool {
    let mut i = 0;
    while i < bytes.len() && (bytes[i] == b'\\' || bytes[i] == b'^') {
        i += 1;
    }
    let segs = match bytes.get(i) {
        Some(0x2E) => &bytes[i + 1..],
        Some(0x2F) => bytes.get(i + 2..).unwrap_or(&[]),
        Some(_) => &bytes[i..],
        None => return false,
    };
    if segs.is_empty() || segs.len() % 4 != 0 {
        return false;
    }
    // Four bytes at a time by index; `chunks` is outside the fragment the
    // extraction translates.
    let mut all = true;
    let mut j = 0;
    while j < segs.len() {
        all = all && is_name_seg(&segs[j..j + 4]);
        j += 4;
    }
    all
}

/// The offset of the first nested `Device` in `aml[start..end]`, or `end`.
pub(super) fn first_nested_device(aml: &[u8], start: usize, end: usize) -> usize {
    let mut j = start;
    while j + 1 < end {
        if aml[j] == EXT_OP_PREFIX && aml[j + 1] == DEVICE_OP {
            return j;
        }
        j += 1;
    }
    end
}

/// The package at `pkg_at` as (package end, name end), when it fits inside
/// `enclosing_end` and its name is well formed.
pub(super) fn package(aml: &[u8], pkg_at: usize, enclosing_end: usize) -> Option<(usize, usize)> {
    let (pkg_len, len_bytes) = match read_pkg_length(aml, pkg_at) {
        Some(v) => v,
        None => return None,
    };
    let pkg_end = match pkg_at.checked_add(pkg_len) {
        Some(e) => e,
        None => return None,
    };
    let name_at = pkg_at + len_bytes;
    let name_end = match skip_name_string(aml, name_at) {
        Some(e) => e,
        None => return None,
    };
    let fits = pkg_end <= enclosing_end && name_end <= pkg_end;
    if fits && valid_name_string(&aml[name_at..name_end]) {
        Some((pkg_end, name_end))
    } else {
        None
    }
}
