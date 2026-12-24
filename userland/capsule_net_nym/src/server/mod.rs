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

//! The net.nym IPC serve loop, its idle ticks, the send queue and link state.

mod authz;
pub mod busy_gap;
mod busy_ticks;
mod connect_tick;
mod directory_clock;
mod directory_outcome;
mod directory_tick;
mod rebind;

mod handlers;
mod keepalive;
pub mod link_health;
mod link_state;
mod offline_wait;
mod outbound;
mod parse_req;
mod pump_tick;
mod reap;
mod report;
mod request;
mod resend_tick;
mod respond;
mod runner;
mod serve_one;

pub use connect_tick::{connected, gateway_lost};
pub use link_state::{link_proven, refused_send, unavailable};
pub use outbound::{enqueue, next_tick_ms, profile_code, set_profile, take_failure, Done, Frame};
pub use resend_tick::{acknowledge, recipient_of, record, resent, waiting};
pub use runner::run;
