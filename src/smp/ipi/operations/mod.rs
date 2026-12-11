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

//! Cross-CPU calls: the per-CPU work queues, sending a call, draining
//! the queue in the CallFunction handler, and the barrier handler.

mod barrier;
mod call;
mod drain;
mod queues;

pub use crate::smp::cpu_id;
pub use barrier::handle_barrier_ipi;
pub use call::{call_on_all, call_on_cpu, call_on_others};
pub use drain::handle_call_function_ipi;
