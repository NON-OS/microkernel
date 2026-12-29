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

//! The Agora names a least size that fits a half of every screen from 1366
//! by 768 up, so it opens on the half beside the Terminal. Its own binary:
//! the scale is one setting for the process.

use nonos_app_skeleton::runner::chrome::learn_display;
use nonos_app_skeleton::runner::half_fit::{named_least, takes_half};
use store_screen_proofs::store::ui::metrics::LEAST;

const SCREENS: [(u32, u32); 5] =
    [(1024, 768), (1366, 768), (1920, 1080), (2560, 1440), (3840, 2160)];

#[test]
fn the_agora_fits_a_half_of_every_screen() {
    for (w, h) in SCREENS {
        for band in [0, 72] {
            learn_display(w, h);
            let at = named_least(LEAST, w, h);
            assert!(takes_half(at, w, h, band), "{w}x{h} band {band}: {at:?}");
        }
    }
}
