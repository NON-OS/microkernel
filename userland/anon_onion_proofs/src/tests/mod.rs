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

//! The simulated network and the lookups run against it.

mod world;

mod abandon_limit_tests;
mod abandon_tests;
mod build_alone_tests;
mod cache_failed_tests;
mod cache_tests;
mod client_auth_tests;
mod connect_address_tests;
mod connect_tests;
mod exit_choice_directory_tests;
mod exit_choice_tests;
mod exit_circuit;
mod exit_far;
mod exit_isolation_more_tests;
mod exit_isolation_tests;
mod exit_net;
mod exit_open;
mod exit_retry_more_tests;
mod exit_retry_once_tests;
mod exit_retry_tests;
#[cfg(test)]
mod exit_spread_again_tests;
mod exit_spread_tests;
mod exit_turn;
mod exit_wait_tests;
mod exit_wait_unavailable_tests;
mod failure_tests;
mod hostile_tests;
mod inflate_bound_tests;
mod inflate_room_tests;
mod install_net;
mod install_tests;
mod isolation_key_tests;
mod isolation_room_tests;
mod isolation_tests;
mod kept_silent_tests;
mod link_gone_tests;
mod log_tests;
mod no_network_tests;
mod onion_isolation_tests;
mod pow_tests;
mod recv_handed_tests;
mod retry_tests;
mod ring_whole_tests;
mod sendme_window_tests;
mod throughput_tests;
