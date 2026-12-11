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

//! Service dependencies for datagram operations and link changes in the host suite.

#[path = "../../../capsule_net_core/src/device/types.rs"]
pub mod device;
#[path = "../../../capsule_net_core/src/iface"]
pub mod iface {
    #[path = "dhcp"]
    pub mod dhcp {
        pub mod create;
        pub mod request_list;
        pub use create::create;
    }
}

pub mod server {
    pub use net_core_proofs::server::{parse_req, respond};
    pub mod reap {
        /// Every owner in this fixture stays alive across retries.
        pub fn reap_now() {}
    }
}

pub mod watch {
    pub use net_core_proofs::watch::key;
    /// The fixture registers no watches.
    pub fn unwatch(_: key::Watched) {}
}

/// Link changes discard the other socket classes as well.
pub mod handles {
    pub fn forget_all() {}
}
pub use handles as listeners;
