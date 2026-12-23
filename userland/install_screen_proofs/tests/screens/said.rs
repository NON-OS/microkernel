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

//! Every answer a screen can be given to show, the longest among them, fits
//! where it is shown, on the smallest canvas and in the window.

use install_screen_proofs::install::state::{Screen, State};
use install_screen_proofs::install::ui::window::{WIN_H, WIN_W};
use nonos_blk_client::Contents;
use nonos_brand::screen::layout::{layout, window_layout};
use nonos_disk::{Keep, NotKept};
use nonos_toolkit::decorations::content_rect;

use crate::bounds::in_place;
use crate::cases::{cases, full_frame, no_image, window_frame};
use crate::machine::{samsung, state};

pub fn fits(at: &str, s: &State) {
    in_place(at, &full_frame(s, 1280, 720, None), &layout(1280, 720));
    let c = content_rect(WIN_W, WIN_H, false);
    in_place(&format!("{at}, window"), &window_frame(s, c.w, c.h), &window_layout(c.w, c.h));
}

#[test]
fn every_answer_to_prepare_fits_the_first_screen() {
    for rc in [0, -95, -11, -2, -114, -13, -5, -1, -38, -110] {
        let s = State { installed: true, handover: Some(rc), ..state(Screen::Welcome) };
        fits(&format!("answer {rc}"), &s);
        fits(&format!("answer {rc}, no image"), &no_image(s));
    }
}

#[test]
fn every_reason_data_cannot_be_kept_fits_the_confirm_screen() {
    let reasons = [
        NotKept::Unread,
        NotKept::Table,
        NotKept::Moved,
        NotKept::Plan,
        NotKept::NoKeyHeader,
        NotKept::MadeBefore,
        NotKept::UnknownWay(9),
        NotKept::EspTooSmall,
    ];
    let case = cases().find(|c| c.name == "04_erase_longest").expect("it is one");
    for why in reasons {
        let s = State { keep: Some(Keep::No(why)), ..(case.make)() };
        fits(&format!("{why:?}"), &s);
    }
}

#[test]
fn everything_a_disk_can_hold_fits_the_list() {
    let all = [
        Contents::Blank,
        Contents::Nonos,
        Contents::OtherGpt,
        Contents::Mbr,
        Contents::Unknown,
        Contents::Unread(-110),
    ];
    for selected in 0..all.len() {
        fits(
            &format!("{:?}", all[selected]),
            &State { disks: all.map(samsung).into(), selected, ..state(Screen::Disks) },
        );
    }
}
