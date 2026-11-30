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

//! net.raw's loop: a request when one comes, and between them the frames
//! the lab card heard, into the capture ring and, for ARP, the neighbour
//! table. Every open checks the caller's capability bits with the kernel
//! (MkCapCheck) and lights the band's raw network mark before it answers;
//! every send goes through nonos_raw_packet::admit, the socket's rate and
//! the lab's own ARP. The mark goes out with the last socket.

extern crate alloc;

mod close;
mod drain;
mod helpers;
mod main_loop;
mod open;
mod recv;
mod send;

pub use main_loop::run;

use crate::card::Card;
use crate::clients::Clients;
use crate::lab::Config;
use crate::neigh::Neighbours;
use crate::ring::Ring;

const SERVICE_PORT: u64 = 4452;
/// How long a receive waits before the card is read again.
const RECV_MS: u64 = 5;
/// Frames read off the card between two requests, at most.
const DRAIN: usize = 64;
/// The band's kind for raw network access (compositor state/indicator.rs).
const KIND_RAW_NET: u32 = 3;
const RAW_NET_INJECT: u64 = 1 << 46;
const RAW_NET_CAPTURE: u64 = 1 << 47;

struct Served {
    lab: Option<Config>,
    card: Option<Card>,
    clients: Clients,
    ring: Ring,
    neighbours: Neighbours,
    lit: bool,
}
