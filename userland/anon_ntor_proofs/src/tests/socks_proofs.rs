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

//! The SOCKS front's shim and the proofs that drive it, as siblings of one another.

#[path = "../shim/socks.rs"]
mod socks;
#[path = "socks_exit_tests.rs"]
mod socks_exit_tests;
#[path = "socks_fake.rs"]
mod socks_fake;
#[path = "socks_frames.rs"]
mod socks_frames;
#[path = "socks_handshake_tests.rs"]
mod socks_handshake_tests;
#[path = "socks_limit_tests.rs"]
mod socks_limit_tests;
#[path = "socks_lost_tests.rs"]
mod socks_lost_tests;
#[path = "socks_missed_tests.rs"]
mod socks_missed_tests;
#[path = "socks_refused_tests.rs"]
mod socks_refused_tests;
#[path = "socks_replay_tests.rs"]
mod socks_replay_tests;
#[path = "socks_status_tests.rs"]
mod socks_status_tests;
#[path = "socks_stream_tests.rs"]
mod socks_stream_tests;
