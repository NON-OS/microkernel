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

//! What a refresh keeps of the catalogue it replaces: the logo each listing
//! already showed. A logo is asked one listing per tick, so a refresh that
//! dropped them all redrew every row with its glyph and then each logo again,
//! one by one: the window flickered on every `r`. A listing is the same one
//! only by its id, which also names where it came from; the description and the gates are
//! still asked again, as the catalogue may have changed under them.

use super::listing::Listing;

/// Move into `new` each logo `old` held for the same listing.
pub fn carry(old: &mut [Listing], new: &mut [Listing]) {
    for l in new.iter_mut() {
        let same = old.iter_mut().find(|o| o.id == l.id);
        if let Some(o) = same {
            l.known.logo = o.known.logo.take();
        }
    }
}
