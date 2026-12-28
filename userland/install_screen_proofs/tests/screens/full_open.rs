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

//! Full screen, the installer reads this boot once its first frame is up,
//! as the window does: nothing else reads it there, and with no image read
//! Enter on Proofs lists no disk.

use install_screen_proofs::install::full::open::open;
use install_screen_proofs::install::state::{Screen, State};
use nonos_app_skeleton::KEY_ENTER;

use crate::again::press;
use crate::machine::image;

#[test]
fn the_full_screen_installer_reads_this_boot_after_its_first_frame() {
    let mut s = State::new();
    let mut frames = Vec::new();
    open(&mut s, |st| frames.push(st.read));
    assert_eq!(frames, [false, true], "the first frame unread, the next one read");
    assert!(s.read);
}

#[test]
fn proofs_lists_the_disks_only_once_an_image_is_read() {
    let mut s = State { screen: Screen::Proofs, ..State::new() };
    press(&mut s, KEY_ENTER);
    assert!(s.screen == Screen::Proofs, "no image, no disk list");
    s.image = Some(image());
    press(&mut s, KEY_ENTER);
    assert!(s.screen == Screen::Disks);
}
