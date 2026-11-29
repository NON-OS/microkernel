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

//! Reading one microdescriptor's keys and exit summary.

use crate::crypto::sha256_software;
use crate::directory::base64::decode;
use crate::directory::lines::{arg, args, lines};

use super::policy::exits_web;
use super::summary::summary;
use super::types::Microdesc;

/*
 * The RSA `onion-key` is read past, not required: TAP is gone, and Tor's
 * microdesc_parse.c no longer needs the key. Live relays still publish one
 * (all 200 of a sample of the 2026-11-27 consensus did), and a relay may stop,
 * so only a parser accepting both is safe across the network.
 */
pub fn parse(body: &[u8]) -> Option<Microdesc> {
    let mut out = Microdesc::default();
    let mut seen_ntor = false;
    for line in lines(body) {
        match line.keyword {
            b"ntor-onion-key" => {
                let raw = decode(arg(line.rest, 0)?)?;
                if raw.len() != 32 {
                    return None;
                }
                out.ntor_onion_key.copy_from_slice(&raw);
                seen_ntor = true;
            }
            b"id" => {
                if arg(line.rest, 0) == Some(b"ed25519") {
                    let raw = decode(arg(line.rest, 1)?)?;
                    if raw.len() != 32 {
                        return None;
                    }
                    out.ed25519_identity.copy_from_slice(&raw);
                }
            }
            /*
             * dir-spec, "family-ids": the families the authorities proved this
             * relay belongs to, one ID each. Two relays sharing any ID are one
             * family. IDs of an unrecognised format are kept like any other, as
             * the spec asks. A repeated line adds to the set rather than
             * replacing it, so a second line can never take a family away.
             */
            b"family-ids" => {
                for id in args(line.rest) {
                    let key = sha256_software(id);
                    if !out.family_ids.contains(&key) {
                        out.family_ids.push(key);
                    }
                }
            }
            b"p" => {
                out.exits_web = exits_web(line.rest);
                out.ports = summary(line.rest).unwrap_or_default();
            }
            _ => {}
        }
    }
    /*
     * ntor key for the handshake, Ed25519 identity to pin the EXTEND2. Tor's
     * authorities list no relay without an Ed25519 identity: all 200 of a
     * sample of the 2026-11-27 consensus carried both.
     */
    if !seen_ntor || out.ed25519_identity.iter().all(|b| *b == 0) {
        return None;
    }
    Some(out)
}
