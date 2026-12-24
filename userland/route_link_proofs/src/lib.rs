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

//! nonos_route_link pure parts, compiled from the files that ship. The
//! modules sit at the crate root under their own names, as they do in the
//! crate, so their `crate::` paths resolve to the same files here.

extern crate alloc;

include!("modules.rs");

/* the decision of the net.ntp, made from the rule above before every exchange. */
// The network choice of the person, mapped once (nonos_route_choice).
#[path = "../../route_choice/src/choice.rs"]
pub mod route_choice;
// The network of an app over the default (nonos_route_choice::app).
// app.rs names the choice module as its crate does.
pub use route_choice as choice;
#[cfg(test)]
mod app_choice_tests;
#[path = "../../route_choice/src/app.rs"]
pub mod route_choice_app;

#[path = "../../capsule_net_ntp/src/decide.rs"]
pub mod ntp_decide;

/// The rule of the app SDK for which network a connection leaves through, over
/// the `pick` of this crate.
pub mod sdk_net;

#[cfg(test)]
mod crowded;
#[cfg(test)]
mod fake;

#[cfg(test)]
mod answer_tests;
#[cfg(test)]
mod choice_tests;
#[cfg(test)]
mod devnet_tests;
#[cfg(test)]
mod direct_tests;
#[cfg(test)]
mod frame_on_tests;
#[cfg(test)]
mod frame_tests;
#[cfg(test)]
mod install_tests;
#[cfg(test)]
mod late_reset_tests;
#[cfg(test)]
mod ntp_tests;
#[cfg(test)]
mod patience_tests;
#[cfg(test)]
mod pick_tests;
#[cfg(test)]
mod reset_bound_tests;
#[cfg(test)]
mod reset_room_tests;
#[cfg(test)]
mod sdk_wait_tests;
#[cfg(test)]
mod sdk_way_tests;
#[cfg(test)]
mod slice_tests;
#[cfg(test)]
mod socks5_request;
#[cfg(test)]
mod socks_tests;
#[cfg(test)]
mod tunnel_fault_tests;
#[cfg(test)]
mod tunnel_open_tests;
#[cfg(test)]
mod tunnel_read_tests;
