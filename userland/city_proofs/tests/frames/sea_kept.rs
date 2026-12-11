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

//! The sea kept for a view is the sea worked for it: laid into frames whose
//! sky differs, and again after the view moves or steps back, every pixel
//! kind, depth, albedo and glow are what `sea` writes.

use city_neon::gbuf::{kind, Gbuf};
use city_neon::iso::View;
use city_neon::sea::{sea, Sea};

/// A frame `w` by `h` whose pixels are sky but for every `gap`th.
fn frame(w: usize, h: usize, gap: usize) -> Gbuf {
    let mut g = Gbuf::new(w, h);
    for i in 0..w * h {
        g.kind[i] = if i % gap == 0 { kind::STREET } else { kind::SKY };
    }
    g
}

fn same(a: &Gbuf, b: &Gbuf) -> bool {
    a.kind == b.kind && a.depth == b.depth && a.albedo == b.albedo && a.emit == b.emit
}

#[test]
fn the_kept_sea_is_the_sea() {
    let mut kept = Sea::default();
    let views = [
        View { ox: 160, oy: 40, out: 0 },
        View { ox: 160, oy: 40, out: 0 },
        View { ox: -30, oy: 90, out: 2 },
    ];
    for (n, view) in views.iter().enumerate() {
        for gap in [3, 7, 1000] {
            let (mut want, mut got) = (frame(320, 180, gap), frame(320, 180, gap));
            sea(&mut want, view);
            kept.lay(&mut got, view, None);
            assert!(same(&got, &want), "view {n} gap {gap}: the kept sea differs");
            let mut tight = frame(320, 180, gap);
            Sea::default().lay(&mut tight, view, Some(0));
            assert!(same(&tight, &want), "view {n} gap {gap}: the sea with no room differs");
        }
    }
}
