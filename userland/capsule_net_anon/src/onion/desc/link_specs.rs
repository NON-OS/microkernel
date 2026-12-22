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

//! The link specifiers of an introduction point: where the relay is and
//! who it is (src/trunnel/link_specifier.trunnel).

/* Link specifier types, src/trunnel/link_specifier.trunnel. */
const SPEC_IPV4: u8 = 0;
const SPEC_LEGACY_ID: u8 = 2;
const SPEC_ED25519_ID: u8 = 3;

/// Where a relay is and who it is: IPv4 address, ORPort, RSA identity and
/// Ed25519 identity.
pub type LinkSpecifiers = ([u8; 4], u16, [u8; 20], [u8; 32]);

/// NSPEC, then each specifier as type, length, body. Unknown types are
/// skipped, as the trunnel parser keeps them unread.
pub fn link_specifiers(raw: &[u8]) -> Option<LinkSpecifiers> {
    let (&count, mut rest) = raw.split_first()?;
    let mut ipv4 = None;
    let mut rsa = None;
    let mut ed = None;
    for _ in 0..count {
        let kind = *rest.first()?;
        let len = *rest.get(1)? as usize;
        let body = rest.get(2..2 + len)?;
        match (kind, len) {
            (SPEC_IPV4, 6) => {
                let port = u16::from_be_bytes([body[4], body[5]]);
                ipv4 = (port != 0).then(|| ([body[0], body[1], body[2], body[3]], port));
            }
            (SPEC_LEGACY_ID, 20) => rsa = body.try_into().ok(),
            (SPEC_ED25519_ID, 32) => ed = body.try_into().ok(),
            _ => {}
        }
        rest = &rest[2 + len..];
    }
    let (address, port) = ipv4?;
    Some((address, port, rsa?, ed?))
}
