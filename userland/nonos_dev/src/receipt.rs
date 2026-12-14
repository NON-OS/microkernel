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

//! The receipt `nonos dev build` writes beside the program (NRC v1,
//! abi/receipt_chain.md): the build shape of nonos_receipt, filled with
//! what a build on this machine knows and nothing it does not. Its quote is
//! empty, since a build quotes no machine; a checker refuses it at the
//! quote step and names it.

use alloc::vec::Vec;

use nonos_hash::sha256;
use nonos_receipt::{build_shape, BuildValues};

pub use nonos_receipt::KIND_LOCAL;

/// What one build made, and from what.
pub struct Made<'a> {
    pub program: &'a [u8],
    /// The tree hash of the sources the build was given (tree.rs).
    pub tree: [u8; 32],
    pub recipe: [u8; 32],
    pub trailer: &'a [u8],
}

/// The bytes of the receipt, or None when a field is longer than the chain
/// carries.
pub fn receipt(made: &Made<'_>) -> Option<Vec<u8>> {
    let v = BuildValues {
        elf_digest: *blake3::hash(made.program).as_bytes(),
        tree_hash: made.tree,
        recipe_digest: made.recipe,
        trailer_digest: sha256(made.trailer),
    };
    build_shape(&v).encode().ok()
}
