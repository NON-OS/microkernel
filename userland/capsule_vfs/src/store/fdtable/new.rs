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

use alloc::vec::Vec;

use super::types::{Store, MAX_OPEN_FDS};

impl Store {
    pub fn new() -> Self {
        let mut fds = Vec::with_capacity(MAX_OPEN_FDS);
        for _ in 0..MAX_OPEN_FDS {
            fds.push(None);
        }
        let (journal, pkg, bundles) = (Vec::new(), Default::default(), Default::default());
        Self {
            files: Vec::new(),
            order: Vec::new(),
            fds,
            fd_gens: alloc::vec![0; MAX_OPEN_FDS],
            opens: 0,
            journal,
            pkg,
            bundles,
            links: Default::default(),
            link_swept: None,
            staged: Vec::new(),
        }
    }
}

impl Default for Store {
    fn default() -> Self {
        Self::new()
    }
}
