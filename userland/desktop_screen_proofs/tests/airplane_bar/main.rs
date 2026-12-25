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

//! Airplane mode turned on and off fifty times under the bar, against a
//! policy store of the test's, the bar reading it as the clock's tick reads
//! it (`indicators::airplane::follow`) and painted after each read. Every
//! time the bar is the mode as the store answers it: on, its pixels are
//! those of the first frame drawn with the mode on, and off those of the
//! first drawn off, and the two are not the same. A read the store does not
//! answer keeps the bar as it was, never turning the words off or on by
//! itself. Nothing the shell keeps grows. Its own binary: the store and the
//! context are the process's.

use std::sync::Mutex;

use desktop_screen_proofs::desk::paint_seen;
use desktop_screen_proofs::render::layout::menubar_height;
use desktop_screen_proofs::render::paint_chrome;
use desktop_screen_proofs::state::indicators::airplane::{follow, on};
use desktop_screen_proofs::state::Context;
use nonos_policy_client::answer_bools;
use nonos_policy_proto::Field;

const POLICY_PORT: u32 = 4060;
const ROUNDS: usize = 50;

/// What the store answers for Airplane mode, None for no answer at all.
static STORE: Mutex<Option<bool>> = Mutex::new(Some(false));

fn store(port: u32, field: Field) -> Option<bool> {
    if port != POLICY_PORT || field != Field::AirplaneMode {
        return None;
    }
    *STORE.lock().unwrap()
}

fn answer(v: Option<bool>) {
    *STORE.lock().unwrap() = v;
}

/// The bar as the screen shows it now.
fn bar(ctx: &Context) -> Vec<u32> {
    let words = (ctx.width * menubar_height()) as usize;
    // SAFETY: shown_va is the chrome paint_seen gave the shell, a Vec of
    // width * height words that lives until the closure this runs in ends,
    // and the bar is its first menubar_height rows.
    let px = unsafe { std::slice::from_raw_parts(ctx.chrome.shown_va() as *const u32, words) };
    px.to_vec()
}

/// The tick's read, then the frame.
fn tick(ctx: &mut Context) -> Vec<u32> {
    follow(ctx.ports.policy_port);
    let _ = paint_chrome(ctx);
    bar(ctx)
}

fn rounds(ctx: &mut Context) {
    let mut drawn: [Option<Vec<u32>>; 2] = [None, None];
    let mut kept = None;
    for i in 0..ROUNDS {
        for want in [true, false] {
            answer(Some(want));
            let px = tick(ctx);
            assert_eq!(on(), want, "{i}: the bar follows the store");
            match &drawn[want as usize] {
                Some(was) => assert!(*was == px, "{i}: drawn as the first frame {want}"),
                None => drawn[want as usize] = Some(px.clone()),
            }
            // Unanswered: the bar keeps what it showed.
            answer(None);
            assert!(tick(ctx) == px, "{i}: an unanswered read keeps the bar {want}");
            assert_eq!(on(), want, "{i}: and the setting it read last");
            let now = (ctx.toasts.iter_live().count(), ctx.back.capacity());
            match kept {
                None => kept = Some(now),
                Some(was) => assert_eq!(now, was, "{i}: nothing kept grows"),
            }
        }
    }
    assert!(drawn[0] != drawn[1], "the bar on is not the bar off");
}

#[test]
fn fifty_airplane_switches_each_leave_the_bar_saying_what_the_store_says() {
    answer_bools(store);
    paint_seen(
        1280,
        800,
        |ctx| {
            ctx.ports.policy_port = POLICY_PORT;
            rounds(ctx);
        },
        |_| (),
    );
}
