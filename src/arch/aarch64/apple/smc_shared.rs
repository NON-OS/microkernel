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

//! The shared buffer of the SMC of the M5, in the region its node names
//! (`region-base`, `region-size`). The kernel maps the one page of 16 KiB the
//! buffer lies in, once the SMC has said where that is and `smc.rs` has held it
//! to the region, as device memory, and only reads it.

use core::arch::asm;
use core::ptr::read_volatile;

use super::smc::{INFO_LEN, SHARED_PAGE};
use crate::arch::aarch64::mmu::pointer::mapped;
use crate::memory::addr::PhysAddr;
use crate::memory::mmio::map_device_memory;

pub struct Shared {
    /// The buffer in the kernel half.
    va: u64,
}

impl Shared {
    /// The buffer at the physical address `at`, held to the region by
    /// `Smc::inbound`; None when its page cannot be mapped.
    pub fn map(at: u64) -> Option<Self> {
        let page = at & !(SHARED_PAGE - 1);
        let va = map_device_memory(PhysAddr::new(page), SHARED_PAGE as usize).ok()?;
        Some(Shared { va: va.as_u64() + (at - page) })
    }

    /// The first bytes, in two reads of 32 bits, once the answer that
    /// they belong to has been read.
    pub fn info(&self) -> [u8; INFO_LEN] {
        // SAFETY: a load barrier over the outer shareable domain, which the SMC
        // is in; it touches no memory and no register.
        unsafe { asm!("dmb oshld", options(nostack, preserves_flags)) };
        let word = |offset| {
            // SAFETY: `map` mapped the page of the buffer, and smc.rs took no
            // buffer that is not aligned to 8 or leaves that page.
            unsafe { read_volatile(mapped::<u32>(self.va, offset)) }.to_le_bytes()
        };
        let ([a, b, c, d], [e, f, ..]) = (word(0), word(4));
        [a, b, c, d, e, f]
    }
}
