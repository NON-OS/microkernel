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

//! The network calls the fetch machine makes without a syscall.

#[path = "../../../../capsule_browser/src/browser/net/drain.rs"]
pub mod drain;
pub mod mixnet;
#[path = "../../../../capsule_browser/src/browser/net/parse_ipv4.rs"]
mod parse_ipv4;
#[path = "../../../../capsule_browser/src/browser/net/recv_kind.rs"]
mod recv_kind;
/* The addresses remembered for the hosts lately visited, which clearing
 * history forgets (shell/clear_kept.rs). */
#[path = "../../../../capsule_browser/src/browser/net/resolve_cache.rs"]
pub mod resolve_cache;

pub use parse_ipv4::parse_ipv4;
pub use recv_kind::{Recv, Source};
pub use resolve_cache::{
    cached, forget_all as forget_addresses, forget_hosts as forget_addresses_of, remember,
    remembered as remembered_hosts,
};
