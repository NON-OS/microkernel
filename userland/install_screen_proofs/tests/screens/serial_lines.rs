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

//! The installer says on serial the boot it read, each screen it shows, the
//! disk it chose, each refusal and each Enter that did nothing, so a walk
//! waits for lines and a stop shows where it stood. The whole key walk runs
//! here on the real screen state and router; no line holds a disk's serial
//! or the word typed for it.

use install_screen_proofs::install::format::bytes;
use install_screen_proofs::install::said::{enter_did_nothing, keyboard, lines, Said};
use install_screen_proofs::install::state::{Screen, State};
use nonos_app_skeleton::KEY_ENTER;
use nonos_blk_client::Contents;

use crate::again::press;
use crate::machine::{disks, image, state};
use crate::plans::planned;

struct Walk {
    s: State,
    said: Said,
    heard: Vec<String>,
}

impl Walk {
    fn hear(&mut self) {
        self.heard.extend(lines(&self.s, &mut self.said));
    }

    /// Enter, and the line the loop says when it left the screen as it was.
    fn enter(&mut self) {
        let was = self.s.screen;
        press(&mut self.s, KEY_ENTER);
        if self.s.screen == was {
            self.heard.push(enter_did_nothing(&self.s));
        }
        self.hear();
    }

    fn typed(&mut self, text: &str) {
        for b in text.bytes() {
            press(&mut self.s, b as u32);
        }
    }
}

#[test]
fn the_whole_key_walk_is_said_screen_by_screen() {
    let s = State { image: Some(image()), read: true, ..State::new() };
    let mut w = Walk { s, said: Said::default(), heard: Vec::new() };
    w.hear();
    w.enter();
    w.enter();
    // What a look finds on a machine with two disks; the host has none.
    w.s.disks = disks(Contents::Blank);
    w.hear();
    w.enter();
    w.typed("abcd");
    w.enter();
    planned(&mut w.s);
    w.hear();
    w.enter();
    let size = bytes(w.s.disks[0].bytes());
    assert_eq!(
        w.heard,
        [
            "[INSTALL] boot read: the image to write is in memory\n".to_string(),
            "[INSTALL] screen 1: welcome\n".into(),
            "[INSTALL] screen 2: proofs\n".into(),
            "[INSTALL] screen 3: disks\n".into(),
            "[INSTALL] screen 4: confirm\n".into(),
            format!("[INSTALL] disk chosen: NVMe, {size}, row 1 of 2\n"),
            "[INSTALL] refused: this boot's store is still loading; choose the disk again\n".into(),
            "[INSTALL] Enter did nothing on confirm: nothing can start on this disk, as said above\n"
                .into(),
            "[INSTALL] Enter did nothing on confirm: the word typed is not the one this screen asks for\n"
                .into(),
        ]
    );
    for d in &w.s.disks {
        let (word, serial) = (d.confirm_word(), d.identity.expect("one").serial_str().to_string());
        for line in &w.heard {
            let low = line.to_ascii_lowercase();
            assert!(!low.contains(&word.to_ascii_lowercase()), "{line:?} holds the word");
            assert!(!line.contains(&serial), "{line:?} holds the serial");
        }
    }
}

#[test]
fn each_line_comes_once() {
    let mut s = state(Screen::Disks);
    let mut said = Said::default();
    let first = lines(&s, &mut said);
    assert_eq!(
        first,
        ["[INSTALL] boot read: the image to write is in memory\n", "[INSTALL] screen 3: disks\n"]
    );
    assert!(lines(&s, &mut said).is_empty());
    s.screen = Screen::Failed;
    assert_eq!(lines(&s, &mut said), ["[INSTALL] screen 9: stopped\n"]);
}

#[test]
fn a_boot_read_with_no_image_says_why() {
    let s = State { read: true, notice: Some("the kernel gave no image".into()), ..State::new() };
    let said = lines(&s, &mut Said::default());
    assert_eq!(said[0], "[INSTALL] boot read: no image to write: the kernel gave no image\n");
    assert!(
        lines(&State::new(), &mut Said::default()) == ["[INSTALL] screen 1: welcome\n"],
        "unread says no read"
    );
}

#[test]
fn an_enter_that_did_nothing_says_why() {
    let unread = State { screen: Screen::Proofs, ..State::new() };
    assert_eq!(
        enter_did_nothing(&unread),
        "[INSTALL] Enter did nothing on proofs: this boot is still being read\n"
    );
    let read = State { read: true, ..unread };
    assert_eq!(
        enter_did_nothing(&read),
        "[INSTALL] Enter did nothing on proofs: there is no image to write\n"
    );
    let mut none = state(Screen::Disks);
    none.disks.clear();
    assert_eq!(
        enter_did_nothing(&none),
        "[INSTALL] Enter did nothing on disks: no disk is listed\n"
    );
    let mut held = state(Screen::Disks);
    held.disks[0].device = None;
    held.disks[0].fault = Some("this boot reads and writes its store now: not offered".into());
    assert_eq!(
        enter_did_nothing(&held),
        "[INSTALL] Enter did nothing on disks: this boot reads and writes its store now: not offered\n"
    );
}

#[test]
fn the_keyboard_is_said_when_it_is_held_and_when_it_goes() {
    assert_eq!(keyboard(false, true), Some("[INSTALL] keyboard: held\n"));
    assert_eq!(keyboard(true, false), Some("[INSTALL] keyboard: not held, asking for it again\n"));
    assert_eq!(keyboard(true, true), None);
    assert_eq!(keyboard(false, false), None);
}
