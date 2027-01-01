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

//! Driving an Apple AIC through its registers: bringing it to a known state,
//! masking and unmasking the lines of the kernel, and taking events.
//!
//! The behaviour is that of Linux drivers/irqchip/irq-apple-aic.c, written
//! afresh: reading the event register acknowledges the event and masks the
//! interrupt it names, and unmasking that interrupt is its end of interrupt.
//! Registers are reached through `Regs`, so the kernel MMIO and a host
//! model of the controller run the same code. Where the windows are and
//! whether they are mapped is the business of the caller.

use super::aic_event::{self, Event};
use super::aic_layout::{self, Counts, Layout, Revision};
pub use super::aic_types::{Refused, Regs, Taken};

/// The IPIs of AIC1, banked per CPU. The kernel sends fast IPIs instead and
/// keeps these masked.
const AIC1_IPI_ACK: u32 = 0x200c;
const AIC1_IPI_MASK_SET: u32 = 0x2024;
const AIC1_IPI_OTHER: u32 = 1 << 0;
const AIC1_IPI_SELF: u32 = 1 << 31;

pub struct Aic<R: Regs> {
    pub(super) core: R,
    /// The window the event register is read from: the core window again
    /// on AIC1.
    events: R,
    pub(super) layout: Layout,
    pub(super) counts: Counts,
}

impl<R: Regs> Aic<R> {
    /// Read what the AIC reports about itself and lay out its registers,
    /// refusing it if they do not fit the windows it was given. Nothing is
    /// written.
    pub fn probe(
        revision: Revision,
        core: R,
        core_size: u64,
        events: R,
        events_size: u64,
    ) -> Result<Self, Refused> {
        let counts = match revision {
            Revision::V1 => aic_layout::counts_v1(core.read(aic_layout::AIC1_INFO)),
            Revision::V2 | Revision::V3 => aic_layout::counts_v2(
                core.read(aic_layout::AIC2_INFO1),
                core.read(aic_layout::AIC2_INFO3),
            ),
        }
        .ok_or(Refused::Counts)?;
        let layout = aic_layout::layout(revision, counts);
        if u64::from(layout.end) > core_size {
            return Err(Refused::CoreWindow);
        }
        if u64::from(layout.event) + 4 > events_size {
            return Err(Refused::EventWindow);
        }
        Ok(Self { core, events, layout, counts })
    }

    pub fn counts(&self) -> Counts {
        self.counts
    }

    pub fn revision(&self) -> Revision {
        self.layout.revision
    }

    /// Every interrupt masked with no software trigger left set, AIC1
    /// delivered to the first CPU, then AIC2 and AIC3 switched on. What
    /// firmware left behind is not trusted.
    pub fn reset(&self) {
        let l = &self.layout;
        let words = self.counts.nr_irq.div_ceil(32);
        for die in 0..self.counts.nr_die {
            let base = die * l.die_stride;
            for w in 0..words {
                self.core.write(l.mask_set + base + 4 * w, u32::MAX);
                self.core.write(l.sw_clr + base + 4 * w, u32::MAX);
            }
            if let Some(target) = l.target_cpu {
                for irq in 0..self.counts.nr_irq {
                    self.core.write(target + base + 4 * irq, 1);
                }
            }
        }
        if l.revision != Revision::V1 {
            let config = self.core.read(aic_layout::AIC2_CONFIG);
            self.core.write(aic_layout::AIC2_CONFIG, config | aic_layout::AIC2_CONFIG_ENABLE);
        }
    }

    /// The share of the calling CPU: on AIC1, its banked IPIs acknowledged and
    /// masked. AIC2 and AIC3 have none.
    pub fn reset_cpu(&self) {
        if self.layout.revision == Revision::V1 {
            self.core.write(AIC1_IPI_ACK, AIC1_IPI_SELF | AIC1_IPI_OTHER);
            self.core.write(AIC1_IPI_MASK_SET, AIC1_IPI_SELF | AIC1_IPI_OTHER);
        }
    }

    /// Mask kernel line `line`. False, with nothing written, when no AIC
    /// interrupt is behind it.
    pub fn mask(&self, line: u32) -> bool {
        self.write_bit(self.layout.mask_set, line)
    }

    /// Unmask kernel line `line`; see `mask`.
    pub fn unmask(&self, line: u32) -> bool {
        self.write_bit(self.layout.mask_clr, line)
    }

    /// Read one event. An interrupt comes back masked, as the read leaves
    /// it, and is unmasked again at its end of interrupt (`aic_open`).
    pub fn take(&self) -> Taken {
        match aic_event::event(self.events.read(self.layout.event)) {
            Event::None => Taken::Nothing,
            Event::Irq { die, irq } => match aic_event::line_of(&self.counts, die, irq) {
                Some(line) => Taken::Line(line),
                None => Taken::Stranded { die, irq },
            },
            Event::IpiOther | Event::IpiSelf => {
                if self.layout.revision == Revision::V1 {
                    self.core.write(AIC1_IPI_ACK, AIC1_IPI_SELF | AIC1_IPI_OTHER);
                }
                Taken::StrayIpi
            }
            Event::Unknown(raw) => Taken::Unknown(raw),
        }
    }

    /// The kernel line of interrupt `irq` of `die`, `None` when the AIC has
    /// no such interrupt.
    pub fn line_of(&self, die: u32, irq: u32) -> Option<u32> {
        aic_event::line_of(&self.counts, die, irq)
    }

    /// Whether an interrupt of this AIC is behind kernel line `line`.
    pub fn reaches(&self, line: u32) -> bool {
        aic_event::source_of(&self.counts, line).is_some()
    }

    fn write_bit(&self, table: u32, line: u32) -> bool {
        let Some((die, irq)) = aic_event::source_of(&self.counts, line) else {
            return false;
        };
        let (offset, bit) = aic_layout::word_of(&self.layout, die, irq);
        self.core.write(table + offset, bit);
        true
    }
}
