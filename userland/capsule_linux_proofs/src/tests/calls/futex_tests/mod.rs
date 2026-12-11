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

//! futex decodes and refuses as the do_futex of Linux does, reads its counts as
//! the ints they are, and a wake takes only waiters whose bitset meets its
//! own, so it can never be used up on a waiter it was not meant for.
//! The operation of FUTEX_WAKE_OP is read as Linux reads it, and a requeue
//! answers both what it woke and what it moved. The call as it ships parks,
//! wakes and times out its waiters as Linux does.

mod calls;
mod counts;
mod decode;
mod futex2;
mod requeue;
mod robust_list;
mod waitv;
mod waitv_refused;
mod wake;
mod wake_op;
