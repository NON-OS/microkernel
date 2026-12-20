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

//! The Buffer wrapper of a `_CRS` value: where the descriptor bytes start
//! once `BufferOp PkgLength BufferSize` is skipped.

use crate::arch::x86_64::acpi::aml::scan::read_pkg_length;

const BUFFER_OP: u8 = 0x11;

/// Strip the Buffer wrapper (`BufferOp PkgLength BufferSize`) off a `_CRS`
/// region and return the raw resource-descriptor byte slice.
///
/// The region may be a bare Buffer value (from `Name (_CRS, Buffer)`) or a
/// method body such as `Return (Buffer)` (from `Method (_CRS) { ... }`), so
/// the BufferOp is not assumed to be the first byte: the first one in the
/// region is unwrapped. With none, the answer is None and the caller
/// byte-scans the whole region.
pub(in crate::arch::x86_64::acpi::aml) fn resource_bytes(crs_value: &[u8]) -> Option<&[u8]> {
    let buf_at = find_buffer_op(crs_value)?;
    let buf = crs_value.get(buf_at..)?;
    // BufferOp PkgLength BufferSize <descriptors...>
    let (_pkg_len, len_bytes) = read_pkg_length(buf, 1)?;
    let after_pkg = 1 + len_bytes;
    // BufferSize is itself a TermArg integer: a small-integer constant here.
    let size_bytes = integer_encoding_len(buf.get(after_pkg..)?)?;
    let data_start = after_pkg + size_bytes;
    buf.get(data_start..)
}

/// Return the index of the first BufferOp (0x11) in `region`, capped so a large
/// slice cannot spin. A method body that returns a template starts with
/// `Return (0xA4) Buffer (0x11) ...`, so the BufferOp is only a byte or two in.
fn find_buffer_op(region: &[u8]) -> Option<usize> {
    region.iter().take(8).position(|&b| b == BUFFER_OP)
}

/// Length in bytes of a leading AML integer constant encoding (ZeroOp, OneOp,
/// or ByteConst/WordConst/DWordConst). Used to skip the Buffer's size operand.
fn integer_encoding_len(data: &[u8]) -> Option<usize> {
    match data.first().copied()? {
        0x00 | 0x01 | 0xFF => Some(1), // ZeroOp, OneOp, OnesOp
        0x0A => Some(2),               // BytePrefix + 1 byte
        0x0B => Some(3),               // WordPrefix + 2 bytes
        0x0C => Some(5),               // DWordPrefix + 4 bytes
        0x0E => Some(9),               // QWordPrefix + 8 bytes
        _ => None,
    }
}
