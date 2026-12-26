// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! A frame the compositor does not take: nothing answers on the host, so
//! every commit here fails. And a wallpaper asked for before the store has
//! loaded.

use nonos_brand::screen::commits::RETRY_MS;
use setup_screen_proofs::render::{previews::Previews, screens, show::show};
use setup_screen_proofs::server::order::PRIVACY;
use setup_screen_proofs::server::wait::{ask_grabs, tick, wait_ms, REGRAB_MS};

use crate::state::context;

#[test]
fn a_frame_not_taken_is_shown_again_with_no_key_pressed() {
    let (mut base, mut back) = (vec![0u32; 1280 * 720], vec![0u32; 1280 * 720]);
    let mut ctx = context(base.as_mut_ptr() as u64, 1280, 720, PRIVACY);
    ctx.back = back.as_mut_ptr() as u64;
    assert_eq!(wait_ms(&ctx, true), REGRAB_MS, "nothing is due: a key or the grabs asked again");
    screens::draw(&ctx);
    show(&mut ctx, 9);
    assert_eq!(wait_ms(&ctx, true), RETRY_MS);
    assert!(tick(&mut ctx), "it is drawn again");
}

/// A store still loading has no wallpaper yet, which is not the same as none.
#[test]
fn no_preview_is_read_before_the_store_has_settled() {
    let mut p = Previews::default();
    assert!(!p.read_next(3, || false, |_| unreachable!("read too early")));
    assert!(p.get(3).is_none() && p.wanted(3) == Some(3), "it is still to be read");
    assert!(p.read_next(3, || true, |i| Some(vec![i as u32])));
    assert_eq!(p.get(3), Some(Some(&[3][..])));
}

/// A grab the router let go of comes back: setup asks for its grabs on
/// every pass until it holds them, then again once a second, and its wait
/// never outlasts that.
#[test]
fn the_grabs_are_asked_for_again_while_held() {
    assert!(ask_grabs(false, 5, 5), "not held: asked on every pass");
    assert!(!ask_grabs(true, 5 + REGRAB_MS - 1, 5));
    assert!(ask_grabs(true, 5 + REGRAB_MS, 5));
    let mut base = vec![0u32; 1280 * 720];
    let ctx = context(base.as_mut_ptr() as u64, 1280, 720, PRIVACY);
    assert!(wait_ms(&ctx, true) <= REGRAB_MS && wait_ms(&ctx, true) > 0);
}
