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

//! What the Agora window asks of the kernel, answered on the host: the demo
//! shim, and the launch, proof and enrol calls, which a frame never reaches.

pub use demo_libc::*;

pub const PROVE_JOB_PROVE: u64 = 1;

pub fn mk_app_launch(_listing: &[u8]) -> i64 {
    -1
}

pub fn mk_prove_job(_kind: u64) -> i64 {
    -1
}

/// # Safety
///
/// Makes no call on the host, so any arguments are sound.
pub unsafe fn syscall_raw(_nr: i64, _args: [u64; 6]) -> i64 {
    -1
}
