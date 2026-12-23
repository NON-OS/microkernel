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

//! Amber is for danger and for nothing else: a screen has it when something
//! is lost, refused or broken, and has none of it otherwise. A disk whose
//! data will be lost stands on a block of it.

use install_screen_proofs::install::state::Screen;
use nonos_brand::screen::layout::layout;
use nonos_brand::screen::theme::REFUSED;

use crate::cases::{cases, full_frame, window_frame};

const SIZE: (u32, u32) = (1280, 720);

#[test]
fn amber_stands_where_there_is_danger_and_nowhere_else() {
    for case in cases() {
        let s = (case.make)();
        for (shot, at) in [
            (full_frame(&s, SIZE.0, SIZE.1, None), "full screen"),
            (window_frame(&s, 758, 670), "window"),
        ] {
            let amber = shot.px.iter().filter(|&&p| p == REFUSED).count();
            assert_eq!(amber > 0, case.amber, "{}, {at}: {amber} amber pixels", case.name);
        }
    }
}

/// The block the disk stands on when what it holds will be lost.
#[test]
fn a_disk_about_to_lose_its_data_stands_on_amber() {
    let l = layout(SIZE.0, SIZE.1);
    let loses = [
        "04_erase",
        "04_erase_typed",
        "04_erase_unknown",
        "04_erase_blank",
        "04_erase_longest",
        "04_erase_toolchains",
        "04_erase_old_nonos",
        "05_update_erase",
        "06_remove",
    ];
    for case in cases() {
        let s = (case.make)();
        if s.screen != Screen::Confirm {
            continue;
        }
        let shot = full_frame(&s, SIZE.0, SIZE.1, None);
        let left = l.col_x - l.reach;
        let row = |y: u32| {
            let at = (y * shot.w + left) as usize;
            shot.px[at..at + (l.col_w + 2 * l.reach) as usize].iter().all(|&p| p == REFUSED)
        };
        assert_eq!(row(l.body_y + 1), loses.contains(&case.name), "{}", case.name);
    }
}
