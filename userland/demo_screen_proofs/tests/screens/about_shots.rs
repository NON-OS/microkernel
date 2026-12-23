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

//! About on every mode and driver, every section: the window wholly on the
//! screen and between the menubar and the dock, and each section painted.

use nonos_app_skeleton::runner::chrome::menubar_for;
use nonos_app_skeleton::{App, InputEvent, InputKind, KEY_TAB};
use nonos_libc::show;

use super::frame::{foot_top, shoot};
use super::modes::{tag, DRIVERS, MODES};
use super::png_file::save;
use demo_screen_proofs::about::About;

const SECTIONS: [&str; 4] = ["proofs", "system", "window", "licenses"];

fn tab() -> InputEvent {
    InputEvent {
        kind: InputKind::KeyDown,
        flags: 0,
        code: KEY_TAB,
        x: 0,
        y: 0,
        delta_x: 0,
        delta_y: 0,
        timestamp_ns: 0,
    }
}

#[test]
fn about_opens_whole_on_every_demo_mode_and_paints_every_section() {
    let _alone = super::frame::alone();
    for driver in DRIVERS {
        for (w, h) in MODES {
            show(w, h, driver);
            let mut about = About::new();
            for name in SECTIONS {
                let shot = shoot(&mut about, w, h);
                let at = shot.at;
                assert!(at.initial_x + at.width <= w, "{w}x{h}: off the right");
                assert!(at.initial_y >= menubar_for(w, h), "{w}x{h}: under the menubar");
                assert!(at.initial_y + at.height <= foot_top(w, h), "{w}x{h}: under the dock");
                save(&format!("about-{}-{w}x{h}-{name}", tag(driver)), &shot.pixels, at.width);
                about.on_event(tab());
            }
        }
    }
}
