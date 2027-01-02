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

//! Reading the link table of the image, and the links of what is installed.

use alloc::vec::Vec;

use crate::linux::file::{key, store_read, visible};

use super::links::Links;

/// As much as the installer may write (install/place_links/table.rs).
const MAX_TABLE: u32 = 1 << 20;

impl Links {
    /// Where the image lists its links: a release file, never written.
    pub const TABLE: &'static [u8] = b"/etc/nonos-links";
    /// Where an install lists the links of its packages.
    pub const ADDED: &'static [u8] = b"/etc/nonos-links-added";

    /// Every link, or none when a table cannot be read.
    pub fn load() -> Links {
        Self::try_load().unwrap_or_default()
    }

    /// Every link, or why a table could not be read.
    pub fn try_load() -> Result<Links, &'static str> {
        let (image, added) = (lines_of(Self::TABLE)?, lines_of(Self::ADDED)?);
        let lines = image.split(|b| *b == b'\n').chain(added.split(|b| *b == b'\n'));
        let pairs = lines.filter_map(|line| {
            let at = line.iter().position(|b| *b == b' ')?;
            let (from, to) = (&line[..at], &line[at + 1..]);
            (from.first() == Some(&b'/') && !to.is_empty())
                .then(|| (visible(b"/", from), to.to_vec()))
        });
        /*
         * A path named twice links where its first line says, so no install
         * moves a link of the image.
         */
        let mut all = alloc::collections::BTreeMap::new();
        pairs.for_each(|(from, to)| _ = all.entry(from).or_insert(to));
        /* In a run of an image, its kept programs stand in for the tree's. */
        all.extend(super::links_own::own());
        Ok(Links(core::cell::RefCell::new(all)))
    }
}

/// The bytes of the table at `at`; none when the store has no such file.
fn lines_of(at: &[u8]) -> Result<Vec<u8>, &'static str> {
    match store_read(&key(at), MAX_TABLE) {
        Err("vfs stat failed") => Ok(Vec::new()),
        read => read,
    }
}
