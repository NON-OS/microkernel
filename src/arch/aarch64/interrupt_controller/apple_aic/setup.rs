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

//! Bringing the AIC up: its revision and windows from the device tree, the
//! probe and reset with every interrupt masked, and the share of each core.

use spin::Once;

use crate::arch::aarch64::apple::aic::Aic;
use crate::arch::aarch64::apple::aic_layout::Revision;
use crate::arch::aarch64::apple::sysregs;
use crate::arch::aarch64::apple::window::Window;
use crate::arch::fdt::find::aic::{AicInfo, AicVersion};

/// The AIC boot brought up; empty on a machine with a GIC.
pub(super) static AIC: Once<Aic<Window>> = Once::new();

/// Whether boot brought an AIC up, and so whether it rather than the GIC
/// stands behind `interrupt_controller`.
pub(in super::super) fn active() -> bool {
    AIC.get().is_some()
}

pub(in super::super) fn bring_up(info: &AicInfo) -> Result<(), &'static str> {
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
    if let Some(routed) = aic.routed() {
        crate::sys::serial::Line::new()
            .str(b"[AIC] firmware routes ")
            .dec(u64::from(routed.count))
            .str(b" interrupts itself, the first die ")
            .dec(u64::from(routed.die))
            .str(b" irq ")
            .dec(u64::from(routed.irq))
            .str(b" to ")
            .dec(u64::from(routed.target))
            .end();
    }
    AIC.call_once(|| aic);
    bring_up_cpu()
}

/// The share of the calling core, on the boot CPU and on each after it.
pub(in super::super) fn bring_up_cpu() -> Result<(), &'static str> {
    let aic = AIC.get().ok_or("the Apple AIC was not brought up on the boot CPU")?;
    aic.reset_cpu();
    sysregs::reset_cpu();
    Ok(())
}
