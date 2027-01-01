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

//! Which interrupts firmware gave a route of their own. IRQ_CFG of AIC2 and
//! AIC3 holds one in bits 3:0 (AIC2_IRQ_CFG_TARGET, irq-apple-aic.c,
//! AsahiLinux/linux at 8488d50). Linux leaves it alone, and at 0 the AIC
//! picks the core. What another value means is not documented, so one is
//! reported and never written.

use super::aic::{Aic, Regs};

const TARGET: u32 = 0xf;

/// How many interrupts have a route, and the first of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Routed {
    pub count: u32,
    pub die: u32,
    pub irq: u32,
    pub target: u32,
}

impl<R: Regs> Aic<R> {
    /// None when every interrupt is left to the AIC, and on AIC1, where the
    /// reset gives each to the first CPU.
    pub fn routed(&self) -> Option<Routed> {
        if self.layout.target_cpu.is_some() {
            return None;
        }
        // IRQ_CFG is a word an interrupt and ends where SW_SET starts.
        let config = self.layout.sw_set - 4 * self.counts.max_irq;
        let mut found: Option<Routed> = None;
        for die in 0..self.counts.nr_die {
            for irq in 0..self.counts.nr_irq {
                let at = config + die * self.layout.die_stride + 4 * irq;
                let target = self.core.read(at) & TARGET;
                if target != 0 {
                    let first = found.unwrap_or(Routed { count: 0, die, irq, target });
                    found = Some(Routed { count: first.count + 1, ..first });
                }
            }
        }
        found
    }
}
