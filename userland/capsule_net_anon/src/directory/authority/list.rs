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

//! The Tor network's directory authorities.

use super::hex::hex;
use super::types::Authority;

/*
 * The nine v3 directory authorities of the Tor network, read out of Tor's
 * src/app/config/auth_dirs.inc (tor main, 2026-11-27): the address and
 * DirPort each serves its documents on, and its v3 identity. Serge, the
 * bridge authority listed there too, has no v3 identity and signs no
 * consensus, so it is not here.
 *
 * The list was checked against the network itself: the consensus valid
 * after 2026-11-27 14:00 names exactly these nine in its dir-source lines,
 * with these addresses and ports, and carries a signature from each; and
 * each identity hashes to the identity key of a current certificate whose
 * self-certification verifies (anon_ntor_proofs, tor_authority_tests.rs).
 *
 * These are the only ways into the network this client knows: Tor's own
 * clients first try fallback mirrors over a relay's ORPort, which this
 * client does not do yet, so every authority is tried before the network
 * is called unreachable.
 */
pub const AUTHORITIES: &[Authority] = &[
    // moria1
    Authority {
        address: [128, 31, 0, 39],
        dir_port: 9231,
        v3ident: hex(b"F533C81CEF0BC0267857C99B2F471ADF249FA232"),
    },
    // tor26
    Authority {
        address: [217, 196, 147, 77],
        dir_port: 80,
        v3ident: hex(b"2F3DF9CA0E5D36F2685A2DA67184EB8DCB8CBA8C"),
    },
    // dizum
    Authority {
        address: [45, 66, 35, 11],
        dir_port: 80,
        v3ident: hex(b"E8A9C45EDE6D711294FADF8E7951F4DE6CA56B58"),
    },
    // gabelmoo
    Authority {
        address: [131, 188, 40, 189],
        dir_port: 80,
        v3ident: hex(b"ED03BB616EB2F60BEC80151114BB25CEF515B226"),
    },
    // dannenberg
    Authority {
        address: [193, 23, 244, 244],
        dir_port: 80,
        v3ident: hex(b"0232AF901C31A04EE9848595AF9BB7620D4C5B2E"),
    },
    // maatuska
    Authority {
        address: [91, 223, 231, 13],
        dir_port: 443,
        v3ident: hex(b"49015F787433103580E3B66A1707A00E60F2D15B"),
    },
    // longclaw
    Authority {
        address: [199, 58, 81, 140],
        dir_port: 80,
        v3ident: hex(b"23D15D965BC35114467363C165C4F724B64B4F66"),
    },
    // faravahar
    Authority {
        address: [216, 218, 219, 41],
        dir_port: 80,
        v3ident: hex(b"70849B868D606BAECFB6128C5E3D782029AA394F"),
    },
    // sekhmet
    Authority {
        address: [204, 13, 164, 118],
        dir_port: 80,
        v3ident: hex(b"E30CF7B3DFA63FBDC5FC9E46EC75C543AB6D7403"),
    },
];
