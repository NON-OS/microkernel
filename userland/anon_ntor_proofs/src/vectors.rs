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

//! The live documents the directory proofs run against.

/*
 * The Tor network's consensus valid after 2026-11-27 14:00, served by gabelmoo
 * (131.188.40.189:80). It is trimmed to six relays (three Guards, all on
 * ORPort 9001) and the whole footer so it can live in the tree; nothing
 * about its syntax is altered.
 */
/// A microdescriptor flavour consensus as the network served it.
pub const CONSENSUS: &[u8] = include_bytes!("../vectors/consensus-microdesc.txt");

/// Three microdescriptors, fetched from gabelmoo for the three Guard
/// flagged relays in it; each hashes to the digest its `m` line names.
pub const MICRODESCS: &[u8] = include_bytes!("../vectors/microdescs.txt");

/// Every authority certificate gabelmoo served at /tor/keys/all on
/// 2026-11-27: the nine current authorities' and seven of keys no
/// authority in the list holds (retired authorities, and bastet's).
pub const TOR_CERTS: &[u8] = include_bytes!("../vectors/tor-authority-certs.txt");
