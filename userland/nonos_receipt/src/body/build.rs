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
//! Link 3, build: the digest of the ELF, the tree it was built from, the
//! toolchain and recipe, who built it, and the inference records behind it.

use alloc::string::String;
use alloc::vec::Vec;

use crate::consts::MAX_INFERENCES;
use crate::error::{Error, Place};
use crate::link::Link;
use crate::read::Reader;
use crate::values::Author;
use crate::write::Writer;

const AT: Place = Place::Link(Link::Build);

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Build {
    pub elf_digest: [u8; 32],
    pub tree_hash: [u8; 32],
    pub target: String,
    pub toolchain_digest: [u8; 32],
    pub recipe_digest: [u8; 32],
    pub author: Author,
    pub reproducible: bool,
    pub inferences: Vec<[u8; 32]>,
}

impl Build {
    pub fn read(r: &mut Reader<'_>) -> Result<Build, Error> {
        let elf_digest = r.fixed("elf_digest")?;
        let tree_hash = r.fixed("tree_hash")?;
        let target = r.text("target")?;
        let toolchain_digest = r.fixed("toolchain_digest")?;
        let recipe_digest = r.fixed("recipe_digest")?;
        let b = r.u8("author")?;
        let author = Author::of(b).ok_or(Error::Closed { at: AT, field: "author", value: b })?;
        let reproducible = r.flag("reproducible")?;
        let n = usize::from(r.u16("inference_count")?);
        if n > MAX_INFERENCES {
            return Err(Error::TooLong { at: AT, field: "inference_count" });
        }
        let mut inferences = Vec::with_capacity(n);
        for _ in 0..n {
            inferences.push(r.fixed("inferences")?);
        }
        Ok(Build {
            elf_digest,
            tree_hash,
            target,
            toolchain_digest,
            recipe_digest,
            author,
            reproducible,
            inferences,
        })
    }

    pub fn write(&self, w: &mut Writer) -> Result<(), Error> {
        w.put(&self.elf_digest);
        w.put(&self.tree_hash);
        w.text(&self.target, "target")?;
        w.put(&self.toolchain_digest);
        w.put(&self.recipe_digest);
        w.u8(self.author as u8);
        w.u8(u8::from(self.reproducible));
        w.count(self.inferences.len(), MAX_INFERENCES, "inference_count")?;
        self.inferences.iter().for_each(|d| w.put(d));
        Ok(())
    }
}
