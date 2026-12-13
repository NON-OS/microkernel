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

//! The registry names a mounted kernel file reads (src/services/registry.rs).
//! The one list here is restated: peers.rs carries the PEERS table and its
//! readers, which no proof outside the IPC tests mounts.
//! process/local_build/tool_peer_tests.rs holds this to the kernel source.

/// The local-build list of src/services/registry/peers.rs.
pub mod peers {
    pub const LOCAL_PEERS: &[&str] = &["vfs_pool"];
}
