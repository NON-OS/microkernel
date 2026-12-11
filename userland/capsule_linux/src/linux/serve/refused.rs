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

//! A call refused on purpose, said and answered. Which calls, and why, is
//! in refused_own.rs, refused_gone.rs and refused_absent.rs.

use crate::linux::abi::errno;

/// The errno for a call refused on purpose, after saying why; None otherwise.
pub fn refused(number: u64) -> Option<u64> {
    let (code, why) = super::refused_own::decided(number)?;
    let name = why.split(':').next().unwrap_or(why);
    crate::linux::boxed::note(crate::linux::boxed::Kind::Barred, name.as_bytes());
    let line = alloc::format!("[LINUX] refused {why}\n");
    let _ = nonos_libc::slice::bytes::debug_line(line.as_ref());
    Some(errno::fail(code))
}
