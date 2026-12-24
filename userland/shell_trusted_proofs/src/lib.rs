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

//! Host proofs for the desktop shell half of the trusted path, on the
//! the rule files of shell (`../capsule_desktop_shell/src/state/`).

extern crate alloc;

pub mod state;
#[cfg(test)]
pub mod store;

#[cfg(test)]
#[path = "../../compositor/src/display/arrange_wire.rs"]
pub mod arrange_wire;
/// What the compositor writes for INPUT_SOURCES, which the shell reads.
#[cfg(test)]
#[path = "../../compositor/src/display/input_list.rs"]
pub mod input_list;
/// The compositor ops and the answer of the arrangement, which the table names.
#[cfg(test)]
#[path = "../../compositor/src/protocol/ops.rs"]
pub mod ncmp;
/// The power-off request and how its answer is read.
#[path = "../../capsule_desktop_shell/src/power_off_client/frame.rs"]
pub mod power_off_frame;
/// The shell ops, and its table of those Settings may send on.
#[path = "../../capsule_desktop_shell/src/protocol/ops.rs"]
pub mod protocol;
#[path = "../../capsule_desktop_shell/src/server/handlers/relay_table.rs"]
pub mod relay_table;
pub mod sealed;
/// The window of the toast panel, counted as the window manager answered.
#[cfg(test)]
#[path = "../../capsule_desktop_shell/src/render/toasts/claim.rs"]
pub mod toast_claim;

#[cfg(test)]
mod attention_tests;
#[cfg(test)]
mod band_sync_tests;
#[cfg(test)]
mod band_tests;
#[cfg(test)]
mod input_menu_rig;
#[cfg(test)]
mod input_menu_tests;
#[cfg(test)]
mod input_offer_tests;
#[cfg(test)]
mod mark_sync_tests;
#[cfg(test)]
mod power_off_frame_tests;
#[cfg(test)]
mod power_off_tests;
#[cfg(test)]
mod relay_tests;
#[cfg(test)]
mod review_ask_tests;
#[cfg(test)]
mod review_said_tests;
#[cfg(test)]
mod router_tests;
#[cfg(test)]
mod toast_claim_tests;
#[cfg(test)]
mod toast_order_tests;
#[cfg(test)]
mod trust_ask_tests;
#[cfg(test)]
mod trust_prompt_tests;
#[cfg(test)]
mod untrust_ask_tests;
