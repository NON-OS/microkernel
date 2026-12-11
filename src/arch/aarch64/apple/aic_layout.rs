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

//! Where the registers of an Apple AIC are, from its revision and what its own
//! capability registers report, and what its event register says.
//!
//! Offsets and fields are those of Linux drivers/irqchip/irq-apple-aic.c.
//! AIC1 keeps everything in one window, its event register among the rest.
//! AIC2 and AIC3 report their interrupt counts, put each die registers one
//! after another from IRQ_CFG (0x2000 on AIC2, 0x10000 on AIC3), and read
//! events from a second window the device tree names. This file only
//! computes; mapping and accessing the windows is that of the caller.

/// The AIC revision, from the device tree compatible.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Revision {
    V1,
    V2,
    V3,
}

/// The INFO register of AIC1; AIC2 and AIC3 INFO1 and INFO3.
pub const AIC1_INFO: u32 = 0x0004;
pub const AIC2_INFO1: u32 = 0x0004;
pub const AIC2_INFO3: u32 = 0x000c;
/// AIC2 and the CONFIG of AIC3, and its enable bit.
pub const AIC2_CONFIG: u32 = 0x0014;
pub const AIC2_CONFIG_ENABLE: u32 = 1 << 0;

const AIC1_EVENT: u32 = 0x2004;
const AIC1_TARGET_CPU: u32 = 0x3000;
/// AIC1 reports no maximum; Linux sizes its tables for this many.
const AIC1_MAX_IRQ: u32 = 0x400;
const AIC2_IRQ_CFG: u32 = 0x2000;
const AIC3_IRQ_CFG: u32 = 0x10000;

/// How many interrupts and dies there are, and how many the register tables
/// are sized for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counts {
    pub nr_irq: u32,
    pub max_irq: u32,
    pub nr_die: u32,
    pub max_die: u32,
}

/// AIC1: one die, its count in INFO[15:0].
pub fn counts_v1(info: u32) -> Option<Counts> {
    check(Counts { nr_irq: info & 0xffff, max_irq: AIC1_MAX_IRQ, nr_die: 1, max_die: 1 })
}

/// AIC2 and AIC3: the count in INFO1[15:0] and the last die in INFO1[27:24];
/// the table sizes in INFO3[15:0] and INFO3[27:24].
pub fn counts_v2(info1: u32, info3: u32) -> Option<Counts> {
    check(Counts {
        nr_irq: info1 & 0xffff,
        max_irq: info3 & 0xffff,
        nr_die: ((info1 >> 24) & 0xf) + 1,
        max_die: (info3 >> 24) & 0xf,
    })
}

/// Counts a layout can be built from: interrupts present, no more than the
/// tables hold, tables a whole number of 32-bit words, and no more dies than
/// the tables are laid out for. Anything else is a register read wrong or a
/// controller this file does not describe.
fn check(c: Counts) -> Option<Counts> {
    let sane = c.nr_irq != 0
        && c.nr_irq <= c.max_irq
        && c.max_irq.is_multiple_of(32)
        && c.nr_die >= 1
        && c.nr_die <= c.max_die.max(1);
    sane.then_some(c)
}

/// Byte offsets into the core window, and the event register offset into
/// the window it is read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub revision: Revision,
    /// In the core window on AIC1, at the start of the event window after.
    pub event: u32,
    /// AIC1 only: one word per interrupt, the CPUs it is delivered to.
    pub target_cpu: Option<u32>,
    pub sw_set: u32,
    pub sw_clr: u32,
    pub mask_set: u32,
    pub mask_clr: u32,
    /// From the registers of one die to those of the next.
    pub die_stride: u32,
    /// The end of the registers of the last die: the core window must reach it.
    pub end: u32,
}

pub fn layout(revision: Revision, c: Counts) -> Layout {
    let words = 4 * (c.max_irq / 32);
    // The registers of each die start with one word per interrupt: AIC1
    // TARGET_CPU, or AIC2 and AIC3 IRQ_CFG.
    let (event, target_cpu, start) = match revision {
        Revision::V1 => (AIC1_EVENT, Some(AIC1_TARGET_CPU), AIC1_TARGET_CPU),
        Revision::V2 => (0, None, AIC2_IRQ_CFG),
        Revision::V3 => (0, None, AIC3_IRQ_CFG),
    };
    let sw_set = start + 4 * c.max_irq;
    let sw_clr = sw_set + words;
    let mask_set = sw_clr + words;
    let mask_clr = mask_set + words;
    // HW_STATE follows MASK_CLR and closes the die.
    let die_stride = mask_clr + 2 * words - start;
    Layout {
        revision,
        event,
        target_cpu,
        sw_set,
        sw_clr,
        mask_set,
        mask_clr,
        die_stride,
        end: start + die_stride * c.nr_die,
    }
}

/// The word and bit of a mask or software-trigger table that hold
/// interrupt `irq` of die `die`, as an offset from the start of that table.
pub fn word_of(l: &Layout, die: u32, irq: u32) -> (u32, u32) {
    (die * l.die_stride + 4 * (irq >> 5), 1 << (irq & 31))
}
