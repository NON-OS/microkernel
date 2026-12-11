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

//! DMA syscall routing: map, unmap, and surface import and unimport, with the
//! map flags checked to fit in `u32`.

use super::args::Args;
use crate::syscall::microkernel::dma::{
    sys_dma_import_surface, sys_dma_map, sys_dma_unimport_surface, sys_dma_unmap,
};
use crate::syscall::microkernel::errnos::ERRNO_INVAL;
use crate::syscall::microkernel::narrow::u32_arg;
use crate::syscall::microkernel::numbers::*;

pub(super) fn handle(nr: u64, a: Args) -> Option<i64> {
    Some(match nr {
        SYS_DMA_MAP => match u32_arg(a.a3) {
            Some(flags) => sys_dma_map(a.a0, a.a1, a.a2, flags, a.a4),
            None => ERRNO_INVAL,
        },
        SYS_DMA_UNMAP => sys_dma_unmap(a.a0),
        SYS_DMA_IMPORT_SURFACE => sys_dma_import_surface(a.a0, a.a1, a.a2, a.a3),
        SYS_DMA_UNIMPORT_SURFACE => sys_dma_unimport_surface(a.a0),
        _ => return None,
    })
}
