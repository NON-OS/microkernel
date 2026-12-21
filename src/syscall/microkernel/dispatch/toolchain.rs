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

//! MkToolchainList and MkToolchainRead routing: the toolchain bundles are fs/toolchains, apart
//! from the data volume calls of data.rs.

use super::args::Args;
use crate::fs::toolchains::{sys_toolchain_list, sys_toolchain_read};
use crate::syscall::microkernel::numbers::{SYS_TOOLCHAIN_LIST, SYS_TOOLCHAIN_READ};

pub(super) fn handle(nr: u64, a: Args) -> Option<i64> {
    Some(match nr {
        SYS_TOOLCHAIN_LIST => sys_toolchain_list(a.a0, a.a1),
        SYS_TOOLCHAIN_READ => sys_toolchain_read(a.a0, a.a1, a.a2, a.a3),
        _ => return None,
    })
}
