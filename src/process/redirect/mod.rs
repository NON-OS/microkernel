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

//! `MkThreadRedirect` (adr/0002-thread-redirect.md): a process sends one of
//! its own threads, computing in user mode, to a handler it chose, at that
//! the next timer return of thread to user mode, and the thread can come back to
//! exactly where it was. What `pthread_cancel` needs for a thread that never
//! calls the library. Linux guests are their supervisors' to stop
//! (process::foreign::interrupt), those of never this call.

mod call;
pub mod decide;
pub mod slots;
mod state;
mod tick;

pub use call::sys_thread_redirect;
pub use state::{dropped, forget_process, forget_thread};
pub use tick::on_user_tick;

/// The highest user-half address: a handler above it is refused when set
/// and never entered at delivery.
const USER_VA_MAX: u64 = 0x0000_7FFF_FFFF_FFFF;
