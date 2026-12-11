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

//! Whether the market lists a release, by the package hash a review names,
//! and the package of the release an install of a listing takes.

use super::Store;

impl Store {
    /// True when some source lists `listing` with a release of package `package`.
    pub fn lists_release(&self, listing: &[u8], package: &[u8; 32]) -> bool {
        self.sources().flat_map(|a| a.index.entries.iter()).any(|e| {
            e.listing_id.as_bytes() == listing
                && e.releases.iter().any(|r| &r.package_hash == package)
        })
    }

    /// The package of the default release of `listing`, the first, which an
    /// install takes (find_release.rs); None when unlisted, or when that
    /// release is pinned by its chunk root alone and names no package.
    pub fn default_package(&self, listing: &[u8]) -> Option<[u8; 32]> {
        let entry = self.sources().flat_map(|a| a.index.entries.iter());
        let first =
            entry.filter(|e| e.listing_id.as_bytes() == listing).find_map(|e| e.releases.first());
        first.map(|r| r.package_hash).filter(|p| *p != [0; 32])
    }
}
