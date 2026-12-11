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
//! Link 1, tests: the task graph, the seal root and the prompt behind it.

use crate::error::{Error, Place};
use crate::link::Link;
use crate::read::Reader;
use crate::values::Origin;
use crate::write::Writer;

const AT: Place = Place::Link(Link::Tests);

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Tests {
    pub origin: Origin,
    pub graph_hash: [u8; 32],
    pub prompt_hash: [u8; 32],
    pub seal_root: [u8; 32],
    pub seal_count: u16,
    pub approved_ms: u64,
}

impl Tests {
    pub fn read(r: &mut Reader<'_>) -> Result<Tests, Error> {
        let b = r.u8("origin")?;
        let origin = Origin::of(b).ok_or(Error::Closed { at: AT, field: "origin", value: b })?;
        Ok(Tests {
            origin,
            graph_hash: r.fixed("graph_hash")?,
            prompt_hash: r.fixed("prompt_hash")?,
            seal_root: r.fixed("seal_root")?,
            seal_count: r.u16("seal_count")?,
            approved_ms: r.u64("approved_ms")?,
        })
    }

    pub fn write(&self, w: &mut Writer) -> Result<(), Error> {
        w.u8(self.origin as u8);
        w.put(&self.graph_hash);
        w.put(&self.prompt_hash);
        w.put(&self.seal_root);
        w.u16(self.seal_count);
        w.u64(self.approved_ms);
        Ok(())
    }
}
