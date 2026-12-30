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

//! Everything net.anon holds between requests, and the ticks that advance it.

pub mod availability;
pub mod availability_rule;
mod batch;
mod body_closed;
pub mod body_room;
mod body_step;
mod cert_rule;
mod circuit_answer;
mod circuit_start;
mod circuit_tick;
pub mod clock_rule;
mod cold_wait;
pub mod cold_wait_rule;
mod dir_certs;
mod dir_consensus;
pub mod dir_install;
mod dir_job;
mod dir_join;
mod dir_load;
mod dir_micro;
mod dir_quorum;
mod dir_ready;
mod dir_refresh;
mod dir_tick;
mod dir_verified;
mod end_streams;
mod fetch_rule;
mod guard;
mod guard_rule;
mod inbound;
mod link_lost;
mod link_stage;
mod link_tick;
pub mod no_path_rule;
mod onion;
mod out;
mod pump;
pub mod refresh_rule;
mod relays;
mod retire;
pub mod ring_rule;
mod roll;
mod route_wait;
pub mod route_wait_rule;
mod settled;
pub mod spread_rule;
mod state;
mod warm;
pub mod warm_rule;
pub mod window_rule;

pub use availability::Availability;
pub use circuit_tick::tick as circuit_tick;
pub use dir_tick::tick as directory_tick;
pub use link_tick::tick as link_tick;
pub use onion::tick as onion_tick;
pub use onion::{forget_client_key, set_client_key, KeyError};
pub use out::{open_stream, send_data, send_end, sendme_tick, SendError};
pub use pump::tick as pump_tick;
pub use retire::tick as retire_tick;
pub use settled::settled;
pub use state::{Bootstrap, Manager};
