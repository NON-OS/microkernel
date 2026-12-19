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

//! Leaving through the network the person chose.
//!
//! `Route::chosen` reads the default network of the system and which anonymity
//! networks run, and `pick` turns that into a route: the Nym mixnet, the
//! Tor network, a direct connection only when that is the default,
//! or no route at all with the reason. `RouteStream` carries bytes over it,
//! and `direct_refusal` says whether a contact that cannot cross an
//! anonymity network (a time server, ICMP, a lookup in the clear) may be
//! made at all.
//!
//! Everything that decides, frames or reads the bytes of a proxy is pure and is
//! compiled into route_link_proofs from these files; `ipc`, `chosen` and
//! `stream` are the thin parts that make the calls.

#![no_std]

extern crate alloc;

mod answer;
mod bounds;
mod carrier;
mod chosen;
mod describe;
#[cfg(feature = "devnet")]
mod devnet;
mod direct_only;
mod frame;
mod frame_on;
mod install;
mod install_stream;
mod ipc;
mod opening;
mod patience;
mod pick;
mod refusal;
#[cfg(feature = "devnet")]
mod rpc_route;
mod slice;
mod socks;
mod stream;
mod stream_on;
mod tunnel;
mod tunnel_io;
mod tunnel_open;

pub use bounds::{NOT_YET_GAP_MS, OPEN_MS};
pub use chosen::direct_refusal;
pub use nonos_route_choice::{Choice, Chosen, How};
// pick.rs and direct_only.rs name the choice by this path, as the host
// proofs that mount them do.
#[cfg(feature = "devnet")]
pub use devnet::{is_devnet_rpc_at, DEVNET_RPC_AT, DEVNET_RPC_HOST, DEVNET_RPC_PORT};
pub use direct_only::direct_refused;
pub use frame::CARRY_MAX;
pub use frame_on::STREAMS_PER_CALLER;
pub use install::{install_stream, INSTALL_STREAMS};
use nonos_route_choice::choice as route_choice;
pub use pick::{
    for_host, install_route, is_onion, pick, private_only, Route, NYM_DOWN, ONION_NEEDED,
    PRIVATE_DOWN, TOR_DOWN, TOR_INSTALLS_DOWN, UNREAD,
};
pub use refusal::Proxy;
pub use slice::Slice;
pub use stream::{RouteOpening, RouteStream};
