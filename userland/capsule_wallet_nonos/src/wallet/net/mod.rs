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

mod bounds;
mod handshake_end;
pub mod last_read;
mod link;
pub mod private_route;
mod probe_rpc_tcp;
mod probe_status;
mod probe_tls_blocked;
mod probe_tls_rpc;
pub mod read_snapshot;
mod read_tls_flight;
mod route_text;
mod rtc_stamp;
mod snapshot_fields;
mod snapshot_parse;
mod status;
pub mod step;
pub mod wallet_route;
mod wallet_route_now;

/* The route type, named once here so the pure files below reach it as
 * `super::Route`, the way wallet_proofs compiles them. */
use nonos_route_link::Route;

/* The RPC name of Local dev chain (P5), named once here so the network table
 * reaches it the way wallet_proofs compiles it. */
#[cfg(feature = "dev-chain")]
pub mod devnet {
    pub use nonos_route_link::DEVNET_RPC_HOST;
}

pub use route_text::{route_part, route_value};
pub use status::NetStatus;
pub use wallet_route::WalletRoute;
