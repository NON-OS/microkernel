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

//! A refresh keeps the logo each listing showed, so `r` redraws no row with
//! its glyph first; a listing gone, or a new one, keeps nothing.

use crate::store::listing::Listing;
use crate::store::logos_kept::carry;
use crate::store::market::Logo;

use super::fixture::listing;

fn with_logo(mut l: Listing, side: u32) -> Listing {
    l.known.logo = Some(Logo { side, rgba: alloc::vec![7; (side * side * 4) as usize] });
    l
}

fn side(l: &Listing) -> Option<u32> {
    l.known.logo.as_ref().map(|g| g.side)
}

#[test]
fn a_refresh_keeps_each_logo_shown() {
    let mut old = alloc::vec![
        with_logo(listing(b"linux.helix", b"Helix"), 4),
        with_logo(listing(b"linux.vim", b"Vim"), 2),
    ];
    let mut new = alloc::vec![
        listing(b"linux.vim", b"Vim"),
        listing(b"linux.micro", b"micro"),
        listing(b"linux.helix", b"Helix"),
    ];
    carry(&mut old, &mut new);
    assert_eq!(side(&new[0]), Some(2), "kept, whatever the order");
    assert_eq!(side(&new[1]), None, "a new listing has none to keep");
    assert_eq!(side(&new[2]), Some(4));
    assert!(!new[0].known.described, "the description is asked again");
}
