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

//! The word. Until it is typed whole the screen asks for it; then it says
//! in amber what Enter does, when that destroys something.

use install_screen_proofs::install::state::State;
use nonos_brand::screen::layout::layout;
use nonos_brand::screen::theme::REFUSED;

use crate::cases::{cases, full_frame};

fn typed(name: &str, word: &str) -> State {
    let case = cases().find(|c| c.name == name).expect(name);
    State { typed: word.into(), ..(case.make)() }
}

/// Amber below the block the disk stands on.
fn warns(s: &State) -> bool {
    let l = layout(1920, 1080);
    let shot = full_frame(s, 1920, 1080, None);
    let below = (l.body_y + l.px(220)) * shot.w;
    shot.px[below as usize..].contains(&REFUSED)
}

#[test]
fn enter_is_offered_in_amber_only_for_the_whole_word() {
    for (name, destroys) in [("04_erase", true), ("06_remove", true), ("05_update", false)] {
        let word = typed(name, "").disks[0].confirm_word();
        assert_eq!(word, "817k");
        for wrong in ["", "8", "817", "817K", "817kk", "s6z1"] {
            assert!(!warns(&typed(name, wrong)), "{name}: \"{wrong}\" is not the word");
        }
        assert_eq!(warns(&typed(name, &word)), destroys, "{name}");
    }
}

/// The word asked for is the disk's own.
#[test]
fn another_disk_asks_for_another_word() {
    let ask = |serial: u8| {
        let mut s = typed("04_erase", "");
        s.disks[0].identity.as_mut().expect("it has one").serial[14] = serial;
        full_frame(&s, 1280, 720, None).px
    };
    let l = layout(1280, 720);
    let below = ((l.body_y + l.px(220)) * 1280) as usize;
    assert!(ask(b'K')[below..] != ask(b'Q')[below..]);
}
