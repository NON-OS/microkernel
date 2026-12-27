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

//! The installer opens before it reads this boot: its constructor asks no
//! kernel, TPM or block driver and copies no image, so its first frame waits
//! on none of them and says it is reading this boot; the reads come once
//! that frame is up (App::after_first_frame, State::read_boot).

use install_screen_proofs::install::state::{Screen, State};
use install_screen_proofs::install::ui::subtitle::subtitle;

use crate::cases::no_image;
use crate::machine::state;
use crate::said::fits;

#[test]
fn the_installer_opens_before_it_reads_this_boot() {
    let s = State::new();
    assert!(!s.read, "nothing read to open");
    assert!(s.image.is_none() && s.notice.is_none() && !s.installed);
    assert!(!s.boot.available && s.boot.capsules.is_none());
    assert_eq!(subtitle(&s), "Reading this boot.");
    fits("opening", &s);
}

#[test]
fn only_a_boot_read_with_no_image_says_it_cannot_install() {
    let unread = State { read: false, ..no_image(state(Screen::Welcome)) };
    assert_eq!(subtitle(&unread), "Reading this boot.");
    let read = no_image(state(Screen::Welcome));
    assert_eq!(subtitle(&read), "This boot cannot install NØNOS.");
}
