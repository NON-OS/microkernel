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

//! A buffer MTP names for itself, held to its SRAM (mtp_sram.rs) and said.

use super::super::mtp_sram;
use super::super::rtkit_session::Named;
use super::described::described;
use crate::sys::serial::Line;

pub(super) fn named(endpoint: u8, bytes: u64, at: u64) -> Named {
    let mtp = described().and_then(|m| m.as_ref().ok()?.as_ref());
    let named = mtp_sram::named(mtp.and_then(|m| m.asc).map(|asc| asc.0), bytes, at);
    let mut l = Line::new();
    l.str(b"[MTP] endpoint ").hex(u64::from(endpoint)).str(b" names a buffer of ").dec(bytes);
    l.str(b" bytes at ").hex(at);
    l.str(if named == Named::Own { b", in its SRAM" } else { b", not in its SRAM: refused" });
    l.end();
    named
}
