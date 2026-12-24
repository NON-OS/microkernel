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

pub mod slice {
    pub mod bytes {
        pub fn debug_line(l: &[u8]) -> i64 {
            crate::mk_debug(l)
        }
    }
    pub mod surface {
        pub fn input_event_post(e: &crate::InputEvent) -> i64 {
            crate::mk_input_event_post(e)
        }
    }
    pub mod into {
        pub fn dma_map_into(d: u64, e: u64, l: u64, f: u32, o: &mut crate::DmaMapOut) -> i64 {
            crate::mk_dma_map(d, e, l, f, o)
        }
    }
    pub mod out {
        /// # Safety
        ///
        /// As those of libc: every bit pattern of the type is a value.
        pub unsafe trait Plain: Copy {}
    }
}
