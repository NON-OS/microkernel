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

//! What the process manager asks of the kernel, answered on the host: the
//! demo shim, with its process table read through `gone`, so a test can end
//! a process between two frames.

pub use demo_libc::*;

pub mod gone;

pub mod slice {
    pub use demo_libc::slice::*;

    pub mod bytes {
        pub use demo_libc::slice::bytes::*;

        /// The table of the demo machine, less the process `gone` names.
        pub fn proc_stat_into(b: &mut [u8]) -> i64 {
            let n = demo_libc::slice::bytes::proc_stat_into(b);
            crate::gone::drop_from(b, n)
        }
    }
}
