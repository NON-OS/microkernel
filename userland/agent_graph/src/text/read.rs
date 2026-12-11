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

use super::draft::Draft;
use super::error::Error;
use super::finish::finish;
use super::line::take;
use crate::graph::Graph;
use crate::limits::MAX_FILE;

/// The graph a file means, or the first thing it gets wrong.
pub fn parse(text: &[u8]) -> Result<Graph, Error> {
    if text.len() > MAX_FILE {
        return Err(Error::at(0, "a graph file is at most 65536 bytes"));
    }
    let mut draft = Draft::default();
    for (i, raw) in text.split(|b| *b == b'\n').enumerate() {
        take(&mut draft, i + 1, raw).map_err(|why| Error::at(i + 1, why))?;
    }
    finish(draft)
}
