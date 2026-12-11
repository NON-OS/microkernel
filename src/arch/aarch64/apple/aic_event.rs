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
//! the interrupts of die in turn. Offsets and fields as aic_layout.rs gives them.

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

/// The kernel numbers shared lines from 32, as the GIC does, and has this
/// many of them; an AIC interrupt that falls past the end has no line.
pub const FIRST_SHARED_LINE: u32 = 32;
pub const LINE_END: u32 = 1020;

/// The kernel line for interrupt `irq` of die `die`: each die interrupts
/// in turn, `nr_irq` lines apiece.
pub fn line_of(c: &Counts, die: u32, irq: u32) -> Option<u32> {
    if die >= c.nr_die || irq >= c.nr_irq {
        return None;
    }
    let line = FIRST_SHARED_LINE + die * c.nr_irq + irq;
    (line < LINE_END).then_some(line)
}

/// The die and interrupt behind a kernel line, the inverse of `line_of`.
pub fn source_of(c: &Counts, line: u32) -> Option<(u32, u32)> {
    let n = line.checked_sub(FIRST_SHARED_LINE)?;
    if c.nr_irq == 0 {
        return None;
    }
    let (die, irq) = (n / c.nr_irq, n % c.nr_irq);
    (line < LINE_END && die < c.nr_die).then_some((die, irq))
}
