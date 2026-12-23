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

//! What the event register of an Apple AIC says, and the line of the kernel for each
//! interrupt: shared lines numbered from 32, as the GIC numbers them, each
//! die in turn, past the numbers a GIC keeps for itself. Offsets and fields
//! as aic_layout.rs gives them.

use super::aic_layout::Counts;

/// What a read of the event register says. Reading it acknowledges the
/// event and masks an interrupt it names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// Nothing more is pending.
    None,
    Irq {
        die: u32,
        irq: u32,
    },
    /// The IPIs of AIC1, from another CPU or this one.
    IpiOther,
    IpiSelf,
    Unknown(u32),
}

const EVENT_TYPE_IRQ: u32 = 1;
const EVENT_TYPE_IPI: u32 = 4;

pub fn event(raw: u32) -> Event {
    let kind = (raw >> 16) & 0xff;
    let number = raw & 0xffff;
    match (raw, kind, number) {
        (0, _, _) => Event::None,
        (_, EVENT_TYPE_IRQ, irq) => Event::Irq { die: raw >> 24, irq },
        (_, EVENT_TYPE_IPI, 1) => Event::IpiOther,
        (_, EVENT_TYPE_IPI, 2) => Event::IpiSelf,
        _ => Event::Unknown(raw),
    }
}

/// The kernel numbers shared lines from 32, as the GIC does. 1020 to 1023 are
/// answers of a GIC and never a line, so the count goes on at 1024.
pub const FIRST_SHARED_LINE: u32 = 32;
pub const LOW_END: u32 = 1020;
pub const HIGH_BASE: u32 = 1024;
/// Interrupts with a line, over all dies: as many as the tables of an M1 Max
/// hold (m1n1 at 1c6e5d89, src/aic_regs.h, AIC_MAX_HW_NUM). The ADT of the M5
/// names interrupts up to 1614. One past the end has no line.
pub const MAX_LINES: u32 = 4096;
const LOW_LINES: u32 = LOW_END - FIRST_SHARED_LINE;
pub const LINE_END: u32 = HIGH_BASE + MAX_LINES - LOW_LINES;

/// The kernel line for interrupt `irq` of die `die`: each die interrupts
/// in turn, `nr_irq` lines apiece.
pub fn line_of(c: &Counts, die: u32, irq: u32) -> Option<u32> {
    if die >= c.nr_die || irq >= c.nr_irq {
        return None;
    }
    match die * c.nr_irq + irq {
        n if n < LOW_LINES => Some(FIRST_SHARED_LINE + n),
        n if n < MAX_LINES => Some(HIGH_BASE + (n - LOW_LINES)),
        _ => None,
    }
}

/// The die and interrupt behind a kernel line, the inverse of `line_of`.
pub fn source_of(c: &Counts, line: u32) -> Option<(u32, u32)> {
    let n = match line {
        FIRST_SHARED_LINE..LOW_END => line - FIRST_SHARED_LINE,
        HIGH_BASE..LINE_END => line - HIGH_BASE + LOW_LINES,
        _ => return None,
    };
    if c.nr_irq == 0 {
        return None;
    }
    let (die, irq) = (n / c.nr_irq, n % c.nr_irq);
    (die < c.nr_die).then_some((die, irq))
}
