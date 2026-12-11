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

//! The IPI work queue of each CPU, one lock each.

use spin::Mutex;

use super::super::types::IpiWorkQueue;
use crate::smp::MAX_CPUS;

// One lock per queue, not one lock over the array. The handler runs in
// interrupt context and takes the same lock the sender uses, so a CallFunction
// IPI landing on a cpu that was itself in the middle of a push would have
// spun in the handler on a lock only the interrupted code could release. Every
// critical section below therefore also masks interrupts, and splitting the
// lock keeps a cpu draining its own queue from blocking a sender aimed
// somewhere else.
pub(super) static IPI_QUEUES: [Mutex<IpiWorkQueue>; MAX_CPUS] =
    [const { Mutex::new(IpiWorkQueue::new()) }; MAX_CPUS];
