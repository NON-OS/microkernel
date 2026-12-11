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
//! Link 7, quote: the NONOSATT v5 document, the whole body. Its own format
//! is read by the attest parser (nsh_attest), never here; this keeps its
//! bytes exactly.

use alloc::vec::Vec;

use crate::error::Error;
use crate::read::Reader;
use crate::write::Writer;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Quote {
    pub document: Vec<u8>,
}

impl Quote {
    pub fn read(r: &mut Reader<'_>) -> Result<Quote, Error> {
        Ok(Quote { document: r.rest().to_vec() })
    }

    pub fn write(&self, w: &mut Writer) -> Result<(), Error> {
        w.put(&self.document);
        Ok(())
    }
}
