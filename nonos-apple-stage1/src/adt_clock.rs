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

//! Where the time of day is on the M5, from the ADT: `pmu-main`, the power
//! chip, under `nub-spmi0`, its SPMI controller. A controller of another
//! generation has another layout, so only generation 4 is taken, with its
//! reply event at the bit spmi_read.rs waits on.

use crate::adt::{Adt, Lineage, Node};
use crate::spmi_read::{LEN, WINDOW_LEN};
use crate::wall_clock::Clock;

const GENERATION: u32 = 4;
/// The number of the reply event: bit 0 of the word at 0x620.
const REPLY_EVENT: u32 = 0x100;

/// The first `N` cells of a property at least that long.
fn cells<const N: usize>(node: &Node<'_>, name: &str) -> Option<[u32; N]> {
    let v = node.prop(name)?;
    let mut out = [0; N];
    for (o, c) in out.iter_mut().zip(v.get(..4 * N)?.chunks_exact(4)) {
        *o = u32::from_le_bytes(c.try_into().ok()?);
    }
    Some(out)
}

/// The clock, None when the ADT has none laid out as on the M5.
pub fn find(adt: &Adt<'_>) -> Option<Clock> {
    let bus = Lineage::<4>::of(adt, "/arm-io/nub-spmi0")?;
    let node = bus.node();
    if !node.is_compatible("aapl,spmi")
        || node.u32("gen") != Ok(GENERATION)
        || cells(&node, "interrupts") != Some([REPLY_EVENT])
    {
        return None;
    }
    let window = bus.reg(0).ok()?;
    if window.1 < WINDOW_LEN || window.0 % 4 != 0 || window.0.checked_add(window.1).is_none() {
        return None;
    }
    let chip = node.child("pmu-main").filter(|c| c.is_compatible("pmu,spmi"))?;
    let [device] = cells(&chip, "reg")?;
    let [offset, len] = cells(&chip, "info-clock_offset")?;
    if device > 0xf || len != LEN as u32 {
        return None;
    }
    let counter = u16::try_from(chip.u32("info-rtc").ok()?).ok()?;
    Some(Clock { window, device: device as u8, counter, offset: u16::try_from(offset).ok()? })
}
