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

//! libc safe forms of the calls this stand-in fakes, each on the
//! the raw call of stand-in, under the names and paths libc gives them.

#![allow(dead_code, clippy::all)]

pub mod slice {
    pub mod bytes {
        pub fn debug_line(l: &[u8]) -> i64 {
            if l.is_empty() {
                -22
            } else {
                crate::mk_debug(l.as_ptr(), l.len())
            }
        }
    }
    pub mod into {
        pub fn pio_grant_into(d: u64, e: u64, bar: u8, f: u32, o: &mut crate::PioGrantOut) -> i64 {
            crate::mk_pio_grant(d, e, bar, f, o)
        }
        pub fn pio_read_into(g: u64, off: u16, w: u8, o: &mut u32) -> i64 {
            crate::mk_pio_read(g, off, w, o)
        }
        pub fn irq_bind_into(
            d: u64,
            e: u64,
            s: u32,
            f: u32,
            n: u32,
            o: &mut crate::IrqBindOut,
        ) -> i64 {
            crate::mk_irq_bind(d, e, s, f, n, o)
        }
        pub fn irq_poll_into(g: u64, o: &mut crate::IrqPollOut) -> i64 {
            crate::mk_irq_poll(g, o)
        }
        pub fn irq_wait_into(g: u64, l: u64, t: u64, o: &mut u64) -> i64 {
            crate::mk_irq_wait(g, l, t, o)
        }
        pub fn dma_map_into(d: u64, e: u64, l: u64, f: u32, o: &mut crate::DmaMapOut) -> i64 {
            crate::mk_dma_map(d, e, l, f, o)
        }
        pub fn mmio_map_into(
            d: u64,
            e: u64,
            b: u32,
            f: u32,
            off: u64,
            l: u64,
            o: &mut crate::MmioMapOut,
        ) -> i64 {
            crate::mk_mmio_map(d, e, b, f, off, l, o)
        }
    }
    pub mod broker {
        pub fn device_list(c: u32, o: &mut [crate::DeviceRecord]) -> i64 {
            let p = if o.is_empty() { core::ptr::null_mut() } else { o.as_mut_ptr() };
            crate::mk_device_list(c as _, p, o.len() as u64)
        }
    }
    pub mod out {
        /// # Safety
        ///
        /// As those of libc: every bit pattern of the type is a value.
        pub unsafe trait Plain: Copy {}
    }
}
