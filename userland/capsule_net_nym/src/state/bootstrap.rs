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

//! `BOOTSTRAP_GATEWAYS`: four compiled entry gateways (IPv4, the name their
//! certificate carries, Ed25519 identity), each dialled over TLS on
//! `TLS_PORT`, and `bootstrap_gateway`, the record for one.

use super::gateway::{Gateway, Transport};
use crate::topology::TlsEntry;

/// Where every compiled gateway holds TLS sessions, as the directory listed
/// each of them on 2026-12-20.
const TLS_PORT: u16 = 9001;

/// A gateway IPv4 address, and the name its certificate carries with its TLS
/// port, built here so a name too long to keep stops the build.
type Endpoint = ([u8; 4], TlsEntry);

/// Entry gateways to try before a directory is available.
///
/// The same pattern Tor uses for fallback directories: a client with no
/// directory yet has to reach the network somehow, and asking it to be
/// configured by hand first is worse than shipping a list that can be
/// replaced. These are only a starting point. Each is reached over TLS whose
/// chain must verify for its name, and authenticated by its identity key
/// during registration, so a stale or hostile entry cannot impersonate a
/// gateway; the worst it can do is fail to answer.
pub const BOOTSTRAP_GATEWAYS: [(Endpoint, [u8; 32]); 4] = [
    (
        ([188, 172, 228, 15], TlsEntry::named("nym-exit-at02.hermes-stakepool.de", TLS_PORT)),
        [
            219, 112, 40, 128, 37, 198, 11, 235, 220, 12, 95, 179, 91, 171, 93, 58, 171, 138, 81,
            0, 87, 128, 223, 189, 68, 255, 51, 42, 131, 120, 34, 26,
        ],
    ),
    (
        ([172, 232, 103, 199], TlsEntry::named("node.darthfruits.ai", TLS_PORT)),
        [
            230, 122, 158, 77, 196, 15, 219, 163, 28, 237, 222, 184, 50, 198, 155, 253, 163, 202,
            39, 51, 155, 239, 74, 98, 79, 193, 59, 183, 122, 96, 114, 117,
        ],
    ),
    (
        ([213, 226, 71, 95], TlsEntry::named("adelita.noisk8.xyz", TLS_PORT)),
        [
            207, 224, 239, 236, 106, 184, 47, 206, 230, 220, 24, 184, 209, 226, 112, 253, 119, 95,
            53, 153, 153, 29, 39, 125, 34, 226, 91, 46, 169, 65, 186, 93,
        ],
    ),
    (
        ([152, 53, 92, 255], TlsEntry::named("nym-exit-at01.hermes-stakepool.de", TLS_PORT)),
        [
            120, 185, 66, 17, 195, 209, 178, 148, 19, 237, 44, 128, 207, 69, 167, 228, 245, 177,
            49, 137, 155, 53, 227, 136, 44, 86, 88, 242, 244, 235, 243, 168,
        ],
    ),
];

/// The next bootstrap entry to try, as a gateway record ready to connect.
pub fn bootstrap_gateway(index: usize) -> Option<Gateway> {
    let ((ip, tls), identity) = *BOOTSTRAP_GATEWAYS.get(index)?;
    Some(Gateway {
        ip,
        port: tls.port,
        stream: 0,
        transport: Transport::WebSocket,
        identity,
        tls: Some(tls),
    })
}
