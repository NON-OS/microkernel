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

//! `STORE_WAIT_MS`: how long net.core waits on vfs for one request of the
//! saved Wi-Fi networks.
//!
//! net.core runs in the High band (the packet path) and vfs_pool in Normal.
//! A call to vfs with no bound waits for ever, so a store busy checking
//! packages at boot held the stack, and every frame with it, behind every
//! runnable Normal program. Each request now waits this long at most; a
//! record not read in time is read on a later pass of the join.

/// Each vfs request of net.core waits at most this long, in ms.
pub const STORE_WAIT_MS: u64 = 500;
