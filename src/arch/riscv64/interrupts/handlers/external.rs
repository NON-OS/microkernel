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

//! One device interrupt from the PLIC: claimed, completed, then handed to the
//! holder of its source. A holder that lets go on another hart while this one
//! has claimed the source leaves it with no handler: it is closed here, and
//! that is said once.

use core::sync::atomic::{AtomicBool, Ordering};

use crate::arch::riscv64::plic::{claim_interrupt, complete_interrupt, disable_irq, dispatch_irq};

use super::fatal::fatal;

static UNCLAIMED: AtomicBool = AtomicBool::new(false);

pub(super) fn handle_external() {
    let Ok(Some(irq)) = claim_interrupt() else { return };
    // Before the handler: the broker disables the source for this hart, and a
    // PLIC ignores the completion of a source that is not enabled for it, so
    // one completed after would never be sent again (riscv-plic-spec, commit
    // f8ec1b7e9b1a, riscv-plic.adoc, Interrupt Completion). A line still
    // asserted pends once more behind the disable and comes when it is lifted.
    if complete_interrupt(irq).is_err() {
        fatal();
    }
    if !dispatch_irq(irq) {
        close_unclaimed(irq);
    }
}

/// Disabled for this hart alone, which enables nothing while it is in the
/// trap: a new holder on another hart has the source enabled for that one.
fn close_unclaimed(irq: u32) {
    if disable_irq(irq).is_err() {
        fatal();
    }
    if !UNCLAIMED.swap(true, Ordering::Relaxed) {
        let mut said = crate::sys::serial::Line::new();
        said.str(b"[PLIC] an interrupt with no handler is closed: ").dec(u64::from(irq)).end();
    }
}
