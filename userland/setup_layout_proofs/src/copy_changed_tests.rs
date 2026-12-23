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

//! A frame is drawn off the screen, and only the rows that differ are copied
//! and sent (brand/src/screen/row_bands.rs).

use crate::row_bands::copy_changed;

/// The screen takes the frame, but for what lies past its width, and only
/// the rows that differ are named.
#[test]
fn the_rows_that_differ_are_copied_and_named() {
    let (spx, w, rows) = (12, 10, 200);
    let mut shown = vec![1u32; spx * rows];
    let mut drawn = shown.clone();
    (drawn[spx * 21 + 9], drawn[spx * 151], drawn[spx * 90 + 11]) = (2, 3, 4);
    let b = copy_changed(&mut shown, &drawn, spx, w);
    let named: Vec<_> = b.as_slice().iter().map(|band| (band.y, band.rows)).collect();
    assert_eq!(named, [(21, 1), (151, 1)]);
    assert_eq!((shown[spx * 21 + 9], shown[spx * 151], shown[spx * 90 + 11]), (2, 3, 1));
    assert!(copy_changed(&mut shown, &drawn, spx, w).as_slice().is_empty());
}

#[test]
fn the_installer_commits_only_what_changed() {
    const PAINT: &str = include_str!("../../capsule_install/src/install/full/surface_paint.rs");
    const DRAW: &str = include_str!("../../capsule_install/src/install/full/draw.rs");
    assert!(PAINT.contains("copy_changed(shown, drawn, w, w)"));
    assert!(PAINT.contains("let at = if self.back != 0 { self.back } else { self.base };"));
    assert!(PAINT.contains("if self.back == 0 {\n            Bands::whole(rows)"));
    assert!(PAINT
        .contains("damage_commit(compositor, request_id, 0, b.y as u32, width, b.rows as u32)"));
    assert!(DRAW.contains("s.show(next(rid));"));
}
