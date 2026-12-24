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
//! Names no resolver is asked for. A .onion name lives inside Tor alone
//! (RFC 7686), and a .local name names a device on this network, which
//! only multicast DNS on the link can answer (RFC 6762): a query for either
//! would say it to the server the lease named and to the path there, and
//! no answer could help. Kept free of smoltcp so the host proofs include it
//! unchanged.

/// The special-use domains no unicast resolver is asked for.
const NEVER: [&[u8]; 2] = [b".onion", b".local"];

/// Whether `name` is in the .onion or .local domain, in any case, with or
/// without the root's trailing dot.
pub fn never_asked(name: &str) -> bool {
    let name = name.strip_suffix('.').unwrap_or(name).as_bytes();
    NEVER.iter().any(|suffix| {
        name.eq_ignore_ascii_case(&suffix[1..])
            || (name.len() > suffix.len()
                && name[name.len() - suffix.len()..].eq_ignore_ascii_case(suffix))
    })
}
