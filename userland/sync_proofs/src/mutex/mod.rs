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

//! The Mutex of the SDK, included via `#[path]` with the poison types it names,
//! and its guard thread-safety checked on the host.

#[path = "../../../sdk/nonos_std/src/sync/poison.rs"]
pub mod poison;
/// The lock as the SDK builds it; its spin yields through nonos_libc, which
/// on the host is the yield of the thread scheduler.
pub mod lock {
    mod nonos_libc {
        pub fn mk_yield() {
            std::thread::yield_now();
        }
    }
    include!("../../../sdk/nonos_std/src/sync/mutex.rs");
}

#[cfg(test)]
mod guard_tests;
