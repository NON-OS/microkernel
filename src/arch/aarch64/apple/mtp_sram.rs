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

//! The SRAM of MTP on the M5, where its RTKit may name a buffer of its own:
//! 1 MiB, as the tree of Asahi Linux gives it beside that ASC (t8142.dtsi,
//! AsahiLinux/linux at 7ca6b7fb9274). Linux agrees to a buffer there without
//! an answer and refuses a named one anywhere else
//! (drivers/soc/apple/rtkit-helper.c and rtkit.c, same commit). The kernel
//! neither maps nor reads it. Pure.

use super::rtkit_session::Named;

const ASC: u64 = 0x3_9460_0000;
const SRAM: (u64, u64) = (0x3_946c_0000, 0x10_0000);

/// What a buffer of `bytes` at `at` is, named by the MTP whose ASC lies at
/// `asc`. Of another ASC no SRAM is known.
pub fn named(asc: Option<u64>, bytes: u64, at: u64) -> Named {
    let end = at.checked_add(bytes).filter(|_| bytes > 0);
    let inside = at >= SRAM.0 && end.is_some_and(|end| end <= SRAM.0 + SRAM.1);
    if asc == Some(ASC) && inside {
        Named::Own
    } else {
        Named::Refused
    }
}
