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

//! The lab server of the recon probe (ci-recon-lab): one HTTP server on the
//! QEMU host (LAB_AT), at port 18082 alone. Its address is private, so off
//! Direct addr_route refuses a stream to it, and the lab image holds no
//! Direct route. Only a build with `recon-lab-route`, a development capsule
//! feature (CAPSULE_DEV_CARGO_FEATURES), compiles this in: it lets that one
//! stream leave directly, never a datagram, a mixnet socket, another port or
//! another address. Pure, so the host proofs hold it.

use super::addr_route::Way;

/// The QEMU host on its user network, where the lab server listens.
pub const LAB_AT: [u8; 4] = [10, 0, 2, 2];
/// The one port the lab server answers on.
pub const LAB_PORT: u16 = 18082;

/// Direct for a stream to exactly the lab server, None for every other connect,
/// which addr_route then decides.
pub fn lab_way(mixnet: bool, stream: bool, dest: Option<[u8; 4]>, port: u16) -> Option<Way> {
    (stream && !mixnet && dest == Some(LAB_AT) && port == LAB_PORT).then_some(Way::Direct)
}
