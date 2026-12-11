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

//! Doubles for what serve/family_futex.rs reaches besides the guests: the
//! family (serve/family.rs), its guests alone, and serve/deliver.rs
//! maybe_deliver, which answers a thread with a caught signal in place of
//! its reply. The host guest queues no signal, so there is never one to
//! deliver and every reply goes out as it is.

use alloc::vec::Vec;

use crate::linux::guest::Guest;

/// serve/family.rs `Family`, its guests alone.
#[derive(Default)]
pub struct Family {
    pub guests: Vec<Guest>,
}

/// serve/deliver.rs answer for a thread with no signal waiting: not
/// answered, so the caller replies.
pub fn maybe_deliver(_guest: &mut Guest, _tid: u32, _reply: u64) -> bool {
    false
}
