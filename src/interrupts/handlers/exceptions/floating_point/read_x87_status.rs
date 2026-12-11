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

//! `read_x87_status`: reads the x87 status word with FNSTSW into
//! `X87Status`.

use super::status::X87Status;

pub(crate) fn read_x87_status() -> X87Status {
    let status: u16;
    // SAFETY: FNSTSW AX copies the x87 status word into AX; no memory.
    unsafe {
        core::arch::asm!("fnstsw ax", out("ax") status, options(nomem, nostack));
    }
    X87Status { bits: status }
}
