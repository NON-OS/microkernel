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
//! Link 4, proofs: the Lean sources' tree hash, the digest of the axiom profile,
//! the toolchain, and the theorem, extra-axiom and sorry counts. A sorry
//! count other than 0 reads; the checker step 4 is what refuses it, so a
//! report names it.

use alloc::string::String;

use crate::error::Error;
use crate::read::Reader;
use crate::write::Writer;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Proofs {
    pub lean_tree_hash: [u8; 32],
    pub profile_digest: [u8; 32],
    pub toolchain: String,
    pub theorems: u32,
    pub extra_axioms: u32,
    pub sorry_count: u32,
}

impl Proofs {
    pub fn read(r: &mut Reader<'_>) -> Result<Proofs, Error> {
        Ok(Proofs {
            lean_tree_hash: r.fixed("lean_tree_hash")?,
            profile_digest: r.fixed("profile_digest")?,
            toolchain: r.text("toolchain")?,
            theorems: r.u32("theorems")?,
            extra_axioms: r.u32("extra_axioms")?,
            sorry_count: r.u32("sorry_count")?,
        })
    }

    pub fn write(&self, w: &mut Writer) -> Result<(), Error> {
        w.put(&self.lean_tree_hash);
        w.put(&self.profile_digest);
        w.text(&self.toolchain, "toolchain")?;
        w.u32(self.theorems);
        w.u32(self.extra_axioms);
        w.u32(self.sorry_count);
        Ok(())
    }
}
