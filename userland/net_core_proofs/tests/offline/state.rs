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

//! Mount the socket storage and the closures used by the running service.

#[path = "../../../capsule_net_core/src/state/with_iface.rs"]
mod access;
#[path = "../../../capsule_net_core/src/state/globals.rs"]
pub mod globals;
#[path = "../../../capsule_net_core/src/state/types.rs"]
pub mod types;
pub use access::*;

#[path = "../../../capsule_net_core/src/state/lease.rs"]
mod lease;
pub use lease::{lease, set_lease};
#[path = "../../../capsule_net_core/src/state/store.rs"]
pub mod store;
pub use super::handles as orphans;
