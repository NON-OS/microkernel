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
//! The world's colours, which no theme reaches, read on every ground a
//! word is drawn on: each ink meets the body-text floor with its spare
//! tenth on the room's ground, the guide's band, a board's face and title,
//! and the band behind a picked row, where a failed install or job shows.

#[path = "../../capsule_terminal/src/world/palette.rs"]
mod palette;

use nonos_toolkit::theme::contrast::{at_least, BODY_DRAWN};
use palette::*;

const GROUNDS: [(&str, u32); 5] =
    [("ground", INK), ("guide", GUIDE_TOP), ("face", FACE), ("head", HEAD), ("band", BAND)];
const INKS: [(&str, u32); 7] = [
    ("cyan", CYAN),
    ("paper", PAPER),
    ("dim", DIM),
    ("amber", AMBER),
    ("green", GREEN),
    ("gold", GOLD),
    ("red", RED),
];

#[test]
fn every_ink_reads_on_every_ground() {
    for (ink, i) in INKS {
        for (ground, g) in GROUNDS {
            assert!(at_least(i, g, BODY_DRAWN), "{ink} on the {ground}");
        }
    }
}

#[test]
fn the_quiet_ink_is_still_quieter_than_paper() {
    assert!(!at_least(DIM, INK, 100) && at_least(PAPER, INK, 100), "dim stays dim");
}
