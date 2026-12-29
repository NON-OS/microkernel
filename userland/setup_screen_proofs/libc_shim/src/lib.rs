// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! What setup asks of the kernel, answered on the host: everything the
//! demo shim answers, the input event layout of the real libc, and the
//! consent and exit calls, which a frame never reaches.

pub use demo_libc::*;
pub use real_libc::InputEvent;

/// A yield lets a millisecond pass on this thread's clock, as one does on a
/// machine, so a wait bounded by the clock ends on the host too: keeping an
/// answer with no store answering (keep/sure.rs keep_now) gives up at its
/// bound instead of turning for ever.
pub fn mk_yield() -> i64 {
    demo_libc::pass_ms(1);
    0
}

/// A frame never exits the process.
pub fn mk_exit(code: i32) -> ! {
    panic!("setup asked to exit with {code}")
}

/// No machine consent on the host.
pub fn mk_local_consent_grant() -> Result<Option<[u8; 32]>, i64> {
    Ok(None)
}

pub fn mk_local_consent_revoke() -> i64 {
    0
}

pub fn mk_local_restore(_token: &[u8; 32]) -> i64 {
    -1
}
