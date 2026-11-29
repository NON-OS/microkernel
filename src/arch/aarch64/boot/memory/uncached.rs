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

//! The uncached block: cut from the low DMA pool, so the pool's devices can
//! reach it, made Normal Non-cacheable in the kernel's own mapping, and
//! handed to the broker's uncached pool. What is left of the low pool is the
//! low pool. Without a block, an uncached grant for a device that does not
//! snoop is refused, never placed in memory the kernel maps cacheable.
//!
//! A machine with no RAM below 4 GiB has no low pool to cut from; every
//! Apple machine is one. Non-cacheable has no address limit of its own, so
//! the block then comes from the top of the allocator's span instead.

use super::dma_window::LowPool;
use super::ram::Ram;
use super::PAGE_SIZE;
use crate::arch::aarch64::boot::info::BootInfo;
use crate::arch::aarch64::dma::carve::split;
use crate::arch::aarch64::mmu::make_block_uncached;
use crate::hardware::broker::dma;
use crate::sys::serial::{self, Line};

pub(super) fn cut(pool: LowPool) -> LowPool {
    let Some((block, rest, rest_bytes)) = split(pool.base, pool.pages as u64 * PAGE_SIZE) else {
        serial::println(b"[DMA] no 2 MiB block in the low pool: no uncached pool");
        return pool;
    };
    if let Err(why) = make_block_uncached(block) {
        Line::new().str(b"[DMA] uncached block not made: ").str(why.as_bytes()).end();
        return pool;
    }
    dma::init_uncached_pool(block);
    LowPool { base: rest, pages: (rest_bytes / PAGE_SIZE) as usize, carved: pool.carved }
}

const BLOCK: u64 = 2 * 1024 * 1024;

/// With no low pool, the highest 2 MiB block of the allocator's span `span`
/// that lies in one usable run and clear of the image, the device tree and
/// every reserved range, taken out of the allocator before anything has
/// asked it for a frame, then made uncached as `cut` makes its block.
pub(super) fn from_span(info: &BootInfo, ram: &Ram, span: (u64, u64), image: (u64, u64)) {
    let clear = |at: u64, (start, end): (u64, u64)| at + BLOCK <= start || end <= at;
    let dtb = (info.dtb_base, info.dtb_base.saturating_add(info.dtb_size));
    let fits = |at: u64| {
        ram.usable.runs().iter().any(|&(start, end)| start <= at && at + BLOCK <= end)
            && clear(at, image)
            && clear(at, dtb)
            && info.reserved.ranges().iter().all(|&r| clear(at, r))
    };
    let mut at = span.1.saturating_sub(BLOCK) & !(BLOCK - 1);
    let block = loop {
        if at < span.0 {
            serial::println(b"[DMA] no low pool and no free 2 MiB block: no uncached pool");
            return;
        }
        if fits(at) {
            break at;
        }
        at -= BLOCK;
    };
    crate::memory::phys::reserve(block, block + BLOCK);
    if let Err(why) = make_block_uncached(block) {
        Line::new().str(b"[DMA] uncached block not made: ").str(why.as_bytes()).end();
        return;
    }
    dma::init_uncached_pool(block);
    Line::new().str(b"[DMA] no low pool: uncached block from RAM at ").hex(block).end();
}
