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

//! The CallFunction IPI handler: run every call queued for this CPU.

use core::sync::atomic::Ordering;

use super::queues::IPI_QUEUES;
use crate::interrupts::disable_interrupts_guard;
use crate::smp::cpu_id;

/// Run everything queued for this cpu. Safe to call outside interrupt context:
/// a cpu spinning for a peer can drain its own queue by hand so the two do not
/// wait on each other.
pub fn handle_call_function_ipi() {
    let my_cpu = cpu_id();

    loop {
        // The work runs with the lock released. It can be arbitrarily long,
        // and a callback that queued more work would otherwise deadlock on a
        // lock its own caller still holds.
        let work = {
            let _irq = disable_interrupts_guard();
            IPI_QUEUES[my_cpu].lock().pop()
        };

        match work {
            Some(w) => {
                (w.func)(w.arg);
                w.done.store(true, Ordering::Release);
            }
            None => break,
        }
    }
}
