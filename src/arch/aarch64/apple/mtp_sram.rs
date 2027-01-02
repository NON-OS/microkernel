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

//! The SRAM of MTP, where its RTKit may name a buffer of its own. Linux
//! agrees to one there without an answer and refuses a named one anywhere else
//! (drivers/soc/apple/rtkit-helper.c and rtkit.c, AsahiLinux/linux at
//! 7ca6b7fb9274). The kernel neither maps nor reads it. Pure.

use super::rtkit_session::Named;

/// What a buffer of `bytes` at `at` is, the SRAM being `sram`, base and
/// length. With no SRAM known it is given, as to any coprocessor.
pub fn named(sram: Option<(u64, u64)>, bytes: u64, at: u64) -> Named {
    let Some((base, len)) = sram else { return Named::Given };
    let inside = at.checked_sub(base).and_then(|from| from.checked_add(bytes));
    if bytes > 0 && inside.is_some_and(|end| end <= len) {
        Named::Own
    } else {
        Named::Refused
    }
}
