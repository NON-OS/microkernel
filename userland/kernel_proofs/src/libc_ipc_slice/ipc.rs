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

//! The two files as libc holds them, beside the request meta they write.

#[path = "../../../libc/src/ipc/slice.rs"]
pub mod slice;
#[path = "../../../libc/src/ipc/slice_recv.rs"]
pub mod slice_recv;

pub mod recv_req {
    /// the IpcReqMeta of libc (ipc/recv_req.rs): 24 bytes, as that file asserts.
    #[repr(C)]
    #[derive(Default)]
    pub struct IpcReqMeta {
        pub version: u16,
        pub reserved: u16,
        pub sender: u32,
        pub enqueued_ms: u64,
        pub request: u64,
    }
}
