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

//! The Apple AIC behind `interrupt_controller`, chosen when the device tree
//! names one.
//!
//! Shared lines come from the AIC: an event read names the interrupt and
//! masks it, and unmasking it is its end of interrupt. Everything a core
//! owns comes as a FIQ from the core itself, with no register that says
//! which source raised it: the fast IPI and the EL1 timers. A fast IPI
//! carries no number, so the kind of IPI is published first in the target
//! pending word, as Linux does, and the target serves each kind under the
//! line the GIC would have used for it.
//!
//! Lines keep the numbering of the GIC, IPIs 0 to 15 and shared lines from 32
//! (`aic_layout::line_of`); the tick is served on whatever line the timer
//! node gave it. Nothing here has run on Apple hardware.

use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use spin::Once;

use crate::arch::aarch64::apple::aic::{Aic, Taken};
use crate::arch::aarch64::apple::aic_layout::{fast_ipi, Revision};
use crate::arch::aarch64::apple::window::Window;
use crate::arch::aarch64::apple::{fiq_sources, sysregs};
use crate::arch::aarch64::boot::multicore::roster;
use crate::arch::aarch64::boot::stack::MAX_CPUS;
use crate::arch::aarch64::cpu::{cpu_id, mpidr_affinity};
use crate::arch::aarch64::timer::tick_line;
use crate::arch::fdt::find::aic::{AicInfo, AicVersion};

static AIC: Once<Aic<Window>> = Once::new();

/// Whether boot brought an AIC up, and so whether it rather than the GIC
/// stands behind `interrupt_controller`.
pub(super) fn active() -> bool {
    AIC.get().is_some()
}

pub(super) fn bring_up(info: &AicInfo) -> Result<(), &'static str> {
    let revision = match info.version {
        AicVersion::V1 => Revision::V1,
        AicVersion::V2 => Revision::V2,
        AicVersion::V3 => Revision::V3,
    };
    let core = Window::new(info.core.0);
    // AIC1 reads its events from the core window.
    let (events, events_size) = match (revision, info.event) {
        (Revision::V1, _) => (core, info.core.1),
        (_, Some((base, size))) => (Window::new(base), size),
        (_, None) => return Err("the Apple AIC's node names no event window"),
    };
    let aic =
        Aic::probe(revision, core, info.core.1, events, events_size).map_err(|r| r.reason())?;
    aic.reset();
    let counts = aic.counts();
    crate::sys::serial::Line::new()
        .str(b"[AIC] AIC")
        .dec(info.version.number())
        .str(b" up: ")
        .dec(u64::from(counts.nr_irq))
        .str(b" interrupts on ")
        .dec(u64::from(counts.nr_die))
        .str(b" die(s), every one masked")
        .end();
    AIC.call_once(|| aic);
    bring_up_cpu()
}

/// The share of the calling core, on the boot CPU and on each after it.
pub(super) fn bring_up_cpu() -> Result<(), &'static str> {
    let aic = AIC.get().ok_or("the Apple AIC was not brought up on the boot CPU")?;
    aic.reset_cpu();
    sysregs::reset_cpu();
    Ok(())
}

pub(super) fn take_irq() -> Option<u32> {
    let aic = AIC.get()?;
    match aic.take() {
        Taken::Line(line) => Some(line),
        Taken::Nothing | Taken::StrayIpi => None,
        // Masked by the read and left so: said once, never served.
        Taken::Stranded { die, irq } => {
            say_once(
                &STRANDED,
                b"[AIC] an interrupt with no kernel line stays masked: die ",
                die,
                b" irq ",
                irq,
            );
            None
        }
        Taken::Unknown(raw) => {
            say_once(&UNKNOWN, b"[AIC] an event of no kind this kernel knows: ", raw, b"", 0);
            None
        }
    }
}

static STRANDED: AtomicBool = AtomicBool::new(false);
static UNKNOWN: AtomicBool = AtomicBool::new(false);

fn say_once(said: &AtomicBool, what: &[u8], a: u32, then: &[u8], b: u32) {
    if said.swap(true, Ordering::Relaxed) {
        return;
    }
    let mut line = crate::sys::serial::Line::new();
    line.str(what).hex(u64::from(a));
    if !then.is_empty() {
        line.str(then).hex(u64::from(b));
    }
    line.end();
}

/// What a FIQ came to on an Apple core.
pub(super) enum Fiq {
    Line(u32),
    /// A source was raising it and has been dealt with, or withdrew.
    Withdrawn,
    /// No source this kernel knows of was raising it.
    Unexplained,
}

/// One source per FIQ: an IPI first, then the tick. A source still raising
/// raises the FIQ again once this one returns, so nothing is dropped by not
/// serving it now. A source the kernel does not use is quieted, or it would
/// raise the FIQ for ever.
pub(super) fn take_fiq() -> Fiq {
    let raised = fiq_sources::raised(&sysregs::snapshot());
    if raised.fast_ipi {
        sysregs::clear_fast_ipi();
    }
    if let Some(line) = take_ipi() {
        return Fiq::Line(line);
    }
    if raised.phys_timer {
        match tick_line() {
            Some(line) => return Fiq::Line(line),
            // Firing before the tick has a line: nothing can serve it yet,
            // and the tick unmasks it when it arms.
            None => sysregs::mask_phys_timer(),
        }
    }
    if raised.virt_timer {
        sysregs::mask_virt_timer();
    }
    if raised.core_pmc || raised.uncore_pmc {
        sysregs::quiet_counters();
    }
    if raised.any() {
        Fiq::Withdrawn
    } else {
        Fiq::Unexplained
    }
}

// The IPIs of each CPU waiting to be served, one bit per IPI line. Set by the
// sender before its fast IPI, cleared by the target as it serves each.
static PENDING: [AtomicU32; MAX_CPUS] = [const { AtomicU32::new(0) }; MAX_CPUS];

/// The lowest IPI waiting on this CPU. With more behind it, the CPU sends
/// itself a fast IPI, since its own was cleared before this read.
fn take_ipi() -> Option<u32> {
    let pending = &PENDING[cpu_id()];
    let waiting = pending.load(Ordering::Acquire);
    if waiting == 0 {
        return None;
    }
    let bit = waiting & waiting.wrapping_neg();
    let before = pending.fetch_and(!bit, Ordering::AcqRel);
    if before & !bit != 0 {
        let own = mpidr_affinity();
        sysregs::send_fast_ipi(fast_ipi(own, own, true));
    }
    Some(bit.trailing_zeros())
}

/// Raise IPI line `line` on the CPU with packed affinity `target`
/// (`cpu::pack_affinity`, what `local_id` returns).
pub(super) fn send_ipi(target: u32, line: u32) -> Result<(), ()> {
    if line >= 16 {
        return Err(());
    }
    let mpidr = u64::from(target & 0x00ff_ffff) | (u64::from(target >> 24) << 32);
    let index = roster::index_of(mpidr).ok_or(())?;
    PENDING[index].fetch_or(1 << line, Ordering::Release);
    sysregs::send_fast_ipi(fast_ipi(mpidr_affinity(), mpidr, true));
    Ok(())
}

pub(super) fn broadcast_ipi(line: u32) -> Result<(), ()> {
    if line >= 16 {
        return Err(());
    }
    let (own, me) = (mpidr_affinity(), cpu_id());
    for index in (0..roster::len()).filter(|&i| i != me) {
        let Some(mpidr) = roster::affinity_of(index) else { continue };
        PENDING[index].fetch_or(1 << line, Ordering::Release);
        sysregs::send_fast_ipi(fast_ipi(own, mpidr, true));
    }
    Ok(())
}

/// Let a shared line through. IPIs and the tick have nothing to open at the
/// AIC: the fast IPI is never masked, and the timer masks itself.
pub(super) fn open(line: u32) {
    if let Some(aic) = AIC.get() {
        aic.unmask(line);
    }
}

const IDLE: u32 = u32::MAX;

// The line of each CPU in service, so a shared line is unmasked exactly once.
// Only the owning CPU touches its slot, with interrupts masked.
static IN_SERVICE: [AtomicU32; MAX_CPUS] = [const { AtomicU32::new(IDLE) }; MAX_CPUS];

pub(super) fn enter(line: u32) -> u32 {
    IN_SERVICE[cpu_id()].swap(line, Ordering::Relaxed)
}

/// End of interrupt for the line in service: a shared line is unmasked; an
/// IPI or the tick has nothing to end.
pub(super) fn complete() {
    let line = IN_SERVICE[cpu_id()].swap(IDLE, Ordering::Relaxed);
    if line != IDLE {
        if let Some(aic) = AIC.get() {
            aic.finish(line);
        }
    }
}

pub(super) fn leave(outer: u32) {
    IN_SERVICE[cpu_id()].store(outer, Ordering::Relaxed);
}
