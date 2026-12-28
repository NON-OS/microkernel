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

//! Setup when the store had not loaded in time: screen 1 says so and what to
//! look at, and a store that loads while screen 1 is shown brings back the
//! answers an earlier boot kept, while one that loads later leaves the
//! answers being given.

use setup_screen_proofs::render::screens::{draw, late};
use setup_screen_proofs::server::late::landed;
use setup_screen_proofs::server::order::{KEYBOARD, NAME, TIME_ZONE};

const SIZES: [(u32, u32); 3] = [(1280, 720), (1920, 1080), (3840, 2160)];

#[test]
fn screen_one_says_the_disk_has_not_loaded_and_what_to_look_at() {
    let said = core::str::from_utf8(late::SAID).unwrap();
    assert!(said.starts_with("The disk this computer started from has not loaded."), "{said}");
    assert!(said.ends_with("From a USB stick? Check it is in."), "{said}");
    let way = core::str::from_utf8(late::WAY).unwrap();
    assert!(way.contains("new answers are kept once it has loaded"), "{way}");
    for (w, h) in SIZES {
        let (mut plain, mut told) = (vec![0u32; (w * h) as usize], vec![0u32; (w * h) as usize]);
        let ctx = crate::state::context(plain.as_mut_ptr() as u64, w, h, KEYBOARD);
        draw(&ctx);
        let mut ctx = crate::state::context(told.as_mut_ptr() as u64, w, h, KEYBOARD);
        ctx.store_late = true;
        draw(&ctx);
        assert_ne!(plain, told, "the notice is drawn at {w}x{h}");
        // Only screen 1 says it: the rest of setup shows what it shows.
        let (mut a, mut b) = (vec![0u32; (w * h) as usize], vec![0u32; (w * h) as usize]);
        let ctx = crate::state::context(a.as_mut_ptr() as u64, w, h, TIME_ZONE);
        draw(&ctx);
        let mut ctx = crate::state::context(b.as_mut_ptr() as u64, w, h, TIME_ZONE);
        ctx.store_late = true;
        draw(&ctx);
        assert_eq!(a, b, "screen 2 at {w}x{h}");
    }
}

#[test]
fn kept_answers_stand_only_while_screen_one_is_shown() {
    let (start, line) = landed(Some(0b10), KEYBOARD);
    assert_eq!(start, Some(0b10));
    assert!(line.ends_with(b"they stand\n"));
    let (start, line) = landed(Some(0b10), NAME);
    assert_eq!(start, None, "past screen 1 the answers given now stand");
    assert!(core::str::from_utf8(line).unwrap().contains("replace those an earlier boot kept"));
    assert_eq!(landed(None, KEYBOARD).0, None, "nothing kept: setup goes on");
}
