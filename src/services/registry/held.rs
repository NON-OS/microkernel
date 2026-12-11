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

//! Endpoints only named services may reach, and what a send straight into a
//! the inbox of the process must satisfy.
//!
//! A driver serves its device raw. The driver of a network card puts what it is
//! sent on the wire past the stack, the route the person chose and Network,
//! and hands back every frame the card heard. The driver of a keyboard hands back
//! keystrokes and, for USB, takes reports it then delivers as typed keys. The
//! USB and I2C controllers carry raw transfers to any device behind them, a
//! USB disk sectors among them; the GPU shows whatever it is given over the
//! whole screen; the sound card plays what it is sent. So each driver is
//! reachable only by the services that drive it, named here by endpoint, and
//! the ones the kernel itself drives by none: the sends never of the kernel
//! pass this list. A caller is one of the named when it owns that endpoint,
//! which the kernel registered for it at spawn and no other capsule may claim.
//!
//! Pure: the kernel registry supplies who owns what; the table is
//! held_table.rs, the cards' held_cards.rs, and the gate held_gate.rs, which
//! also reads the holds the kernel sets at run time. Held in kernel_proofs.

// The tables beside this file are mounted by path, so kernel_proofs, which
// mounts this file alone, reads them too; the registry re-exports displays.
#[path = "held_cards.rs"]
pub(crate) mod cards;
#[path = "displays.rs"]
pub(crate) mod displays;
#[path = "held_gate.rs"]
mod gate;
#[path = "held_table.rs"]
mod table;

use cards::card_callers;
pub(crate) use gate::{endpoint_admits, inbox_admits};
use table::{DISPLAY_CALLERS, HELD};

/// The services that may reach `endpoint`, or None when anyone the
/// endpoint capabilities admit may.
pub(crate) fn callers_of(endpoint: &str) -> Option<&'static [&'static str]> {
    if displays::DISPLAYS.contains(&endpoint) {
        return Some(DISPLAY_CALLERS);
    }
    card_callers(endpoint)
        .or_else(|| HELD.iter().find(|(name, _)| *name == endpoint).map(|(_, callers)| *callers))
}
