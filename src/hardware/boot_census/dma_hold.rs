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
//! The devices of a census row nothing claimed that the no-IOMMU posture
//! keeps from DMA, counted held with that reason rather than missing. With no
//! remapping unit, the allowlist posture lets one storage and one display
//! controller reach memory and refuses every other bus master, as its own
//! [IOMMU] line says; with the posture refused, it refuses every one. Pure,
//! so the rule is held on the host (hwreport_proofs).

use super::rule::{Count, Facts};

pub const ONE_EACH: &str = "no IOMMU, only one storage and one display controller may use DMA";
pub const NONE_MAY: &str = "no IOMMU, no controller may use DMA";

/// What this boot lets a bus master without an IOMMU do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dma {
    /// A remapping unit confines every claim.
    Confined,
    /// The allowlist posture: one storage and one display controller.
    OneEach,
    /// The posture refused: none.
    NoneMay,
}

/// The unclaimed devices of `c` held for `why`: every one, or where the row
/// has a slot (`slot`), only those beyond the controller that came up in it.
fn hold(c: &mut Count, why: &'static str, slot: bool) {
    let unclaimed = c.expected.saturating_sub(c.up);
    if unclaimed == 0 || (slot && c.up == 0) {
        return;
    }
    c.expected = c.up;
    c.held = c.held.saturating_add(unclaimed);
    c.held_why.get_or_insert(why);
    c.unclaimed_by = None;
}

/// Hold in `f` the bus masters `dma` keeps from memory: storage and display
/// past their one slot, and network, USB and audio controllers outright.
pub fn hold_unconfined(f: &mut Facts, dma: Dma) {
    let (why, slot) = match dma {
        Dma::Confined => return,
        Dma::OneEach => (ONE_EACH, true),
        Dma::NoneMay => (NONE_MAY, false),
    };
    hold(&mut f.storage, why, slot);
    hold(&mut f.display, why, slot);
    for c in [&mut f.network, &mut f.usb, &mut f.audio] {
        hold(c, why, false);
    }
}
