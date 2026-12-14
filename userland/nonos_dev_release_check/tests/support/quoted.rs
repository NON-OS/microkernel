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
//! The receipt `nonos dev build` writes, with link 7 a publish document
//! (ADR 0003) built by the builders of nsh_attest_proofs.

use nonos_receipt::{build_shape, quoted, BuildValues, Chain};

use super::receipt::build;

/// The developer key of the listing the tests publish under.
pub const PUBLISHER: [u8; 32] = [0xA7; 32];

/// The receipt `nonos dev build` writes for `elf`, admitted with a trailer
/// whose SHA-256 is `trailer_digest`, quoted at publish for `app_key`.
pub fn quoted_build(
    elf: &[u8],
    recipe: [u8; 32],
    trailer_digest: [u8; 32],
    app_key: [u8; 32],
) -> Vec<u8> {
    let v = BuildValues {
        elf_digest: *blake3::hash(elf).as_bytes(),
        tree_hash: [2; 32],
        recipe_digest: recipe,
        trailer_digest,
    };
    let built = build_shape(&v).encode().unwrap();
    let head = Chain::decode(&built).unwrap().head();
    quoted(&built, &build::publish::Pub::honest(head, app_key).bytes()).unwrap()
}
