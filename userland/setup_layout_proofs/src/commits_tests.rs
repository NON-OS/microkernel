// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! A commit the compositor did not take is made again, whole, whatever the
//! next frame changed (brand/src/screen/commits.rs).

use crate::row_bands::{copy_changed, Bands};
use crate::screen::commits::Commits;

const ROWS: usize = 200;

/// The frame `drawn` put on `shown` and committed; `heard` is what the
/// compositor has taken off the surface so far, and `up` whether it answers.
fn frame(c: &mut Commits, shown: &mut [u32], drawn: &[u32], heard: &mut [u32], up: bool) -> usize {
    let mut sent = 0;
    c.send(copy_changed(shown, drawn, 1, 1), ROWS, |b| {
        sent += 1;
        if up {
            heard[b.y..b.y + b.rows].copy_from_slice(&shown[b.y..b.y + b.rows]);
        }
        up
    });
    sent
}

#[test]
fn rows_of_a_failed_commit_reach_the_screen_with_the_next() {
    let (mut c, mut drawn) = (Commits::default(), vec![1u32; ROWS]);
    let (mut shown, mut heard) = (vec![0u32; ROWS], vec![0u32; ROWS]);
    frame(&mut c, &mut shown, &drawn, &mut heard, true);
    assert!(heard == drawn && !c.owed());
    drawn[20] = 2;
    frame(&mut c, &mut shown, &drawn, &mut heard, false);
    assert!(c.owed() && heard[20] == 1, "it was not taken");
    // The same frame again changes no row, and still brings the lost one.
    frame(&mut c, &mut shown, &drawn, &mut heard, true);
    assert!(heard == drawn && !c.owed());
    assert_eq!(frame(&mut c, &mut shown, &drawn, &mut heard, true), 0, "nothing is owed");
}

/// One band of several refused is enough, and it stays owed until all of the
/// surface is taken.
#[test]
fn one_band_refused_owes_the_whole_surface() {
    let mut c = Commits::default();
    let mut bands = Bands::new();
    for y in [10, 100] {
        bands.add(y);
    }
    c.send(bands, ROWS, |b| b.y != 100);
    assert!(c.owed());
    c.send(bands, ROWS, |_| false);
    assert!(c.owed());
    let mut sent = Vec::new();
    c.send(bands, ROWS, |b| {
        sent.push((b.y, b.rows));
        true
    });
    assert_eq!(sent, [(0, ROWS)]);
    assert!(!c.owed());
}

/// Both loops go through it, and come back while something is owed.
#[test]
fn setup_and_the_installer_come_back_for_an_owed_commit() {
    const PAINT: &str = include_str!("../../capsule_install/src/install/full/surface_paint.rs");
    const RUN: &str = include_str!("../../capsule_install/src/install/full/run.rs");
    const SHOW: &str = include_str!("../../capsule_setup_wizard/src/render/show.rs");
    assert!(PAINT.contains("self.commits.send(bands, rows, |b| {"));
    assert!(RUN.contains("commit: s.commits.owed(),"));
    assert!(RUN.contains("| art | s.commits.owed();"));
    assert!(SHOW.contains("ctx.commits.send(bands, ctx.height as usize, |b| {"));
}
