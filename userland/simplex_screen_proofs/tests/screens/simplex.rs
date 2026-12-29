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

//! Each state drawn into the content area the runner gives the window on a
//! 720p and a 1080p canvas, at the scale the runner learns from each. Its
//! least size fits a half of a 1366x768, a 1080p and a 2160p screen, so it
//! asks for one; a chat is drawn on each such half.

use nonos_app_skeleton::runner::chrome::work_area;
use nonos_app_skeleton::runner::chrome::{learn_display, quarters_for};
use nonos_app_skeleton::runner::fit_rule::fit_manifest;
use nonos_app_skeleton::runner::half_fit::{named_least, takes_half};
use nonos_app_skeleton::runner::snap_rule::{half, Side};
use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::decorations::content_rect_at;
use nonos_toolkit::design::scale::scale;
use simplex_screen_proofs::model::says::{NOT_ALLOWED, NOT_SET_UP};
use simplex_screen_proofs::model::screen::Screen;
use simplex_screen_proofs::model::state::Model;
use simplex_screen_proofs::ui::manifest::{manifest, LEAST};
use simplex_screen_proofs::ui::paint::paint;
use simplex_screen_proofs::ui::view::View;

use crate::golden::check;
use crate::shot::Shot;
use crate::states;

/// Each canvas and the scale, in quarters, the runner is held to pick for it.
const CANVASES: [(u32, u32, u32); 2] = [(1280, 720, 4), (1920, 1080, 5)];

/// The screens a half is drawn on.
const HALVES: [(u32, u32); 3] = [(1366, 768), (1920, 1080), (3840, 2160)];

/// A frame name and the model it is drawn from.
type Drawn = (&'static str, fn() -> Model);

pub const STATES: [Drawn; 10] = [
    ("simplex_01_chat_200", states::chat_200),
    ("simplex_02_group_50", states::group_50),
    ("simplex_03_picture", states::picture),
    ("simplex_04_file_waiting", states::file_waiting),
    ("simplex_05_file_failed", states::file_failed),
    ("simplex_06_no_route", states::no_route),
    ("simplex_07_first_name", states::first_name),
    ("simplex_08_first_empty", states::first_empty),
    ("simplex_09_none_open", states::none_open),
    ("simplex_10_first_invite", states::first_invite),
];

/// Each wait and each failure from first start to first chat, drawn on a
/// 1080p canvas and on half its width, where every line must still say
/// what it waits for or what to do.
const WAIT_CANVASES: [(u32, u32, u32); 2] = [(1920, 1080, 5), (960, 1080, HALF_QUARTERS)];
const HALF_QUARTERS: u32 = 4;

/// A frame name, the model, and the pane the start has it show.
type Waited = (&'static str, fn() -> Model, Screen);

pub const WAITS: [Waited; 10] = [
    ("simplex_wait_01_installing", states::installing, Screen::Installing),
    ("simplex_wait_02_starting", states::installing, Screen::Starting),
    ("simplex_wait_03_name_asked", states::name_asked, Screen::Chats),
    ("simplex_wait_04_connecting", states::connecting, Screen::Chats),
    ("simplex_wait_05_no_route", states::no_route, Screen::Chats),
    ("simplex_fail_01_not_allowed", states::installing, Screen::Stopped(NOT_ALLOWED)),
    ("simplex_fail_02_not_set_up", states::installing, Screen::Stopped(NOT_SET_UP)),
    ("simplex_fail_03_bad_link", states::bad_link, Screen::Chats),
    ("simplex_fail_04_server_refused", states::server_refused, Screen::Chats),
    ("simplex_fail_05_no_room", states::no_room, Screen::Chats),
];

/// The window sized as fit_display sizes it, with no dock band.
pub fn shot(canvas: (u32, u32, u32), model: &Model) -> Shot {
    shot_on(canvas, model, Screen::Chats)
}

/// The window on `screen`, as the start has the right pane show it.
pub fn shot_on((dw, dh, quarters): (u32, u32, u32), model: &Model, screen: Screen) -> Shot {
    assert_eq!(quarters_for(dw, dh), quarters, "the scale the runner picks for {dw}x{dh}");
    learn_display(dw, dh);
    let mut m = manifest();
    (m.width, m.height) = (scale().px(m.width), scale().px(m.height));
    let at = fit_manifest(m, dw, dh, 0);
    let c = content_rect_at(at.width, at.height, false, quarters);
    let (w, h) = (c.w, c.h);
    let mut px = vec![0u32; (w * h) as usize];
    let view = View::new(model, screen, None);
    paint(&mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h }, &view);
    Shot { w, h, px }
}

/// The chat drawn on the right half of a `dw` by `dh` screen, with no dock
/// band, once its least size is held to fit that half.
fn on_half((dw, dh): (u32, u32), model: &Model) -> Shot {
    learn_display(dw, dh);
    assert!(takes_half(named_least(LEAST, dw, dh), dw, dh, 0), "{dw}x{dh}: no half");
    let q = quarters_for(dw, dh);
    let (_, _, ww, wh) = half(Side::Right, work_area(dw, dh, 0), q);
    let c = content_rect_at(ww, wh, false, q);
    let (w, h) = (c.w, c.h);
    let mut px = vec![0u32; (w * h) as usize];
    let view = View::new(model, Screen::Chats, None);
    paint(&mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h }, &view);
    Shot { w, h, px }
}

/* One test: the scale is one setting for the process. */
#[test]
fn the_simplex_window_matches_its_goldens_on_each_canvas() {
    for canvas in CANVASES {
        for (name, state) in STATES {
            check(name, &shot(canvas, &state()));
        }
    }
    for canvas in WAIT_CANVASES {
        for (name, state, screen) in WAITS {
            check(name, &shot_on(canvas, &state(), screen));
        }
    }
    for canvas in WAIT_CANVASES {
        for steps in [1, 7] {
            asker_named(canvas, steps);
        }
    }
    for screen in HALVES {
        check("simplex_half_01_chat_200", &on_half(screen, &states::chat_200()));
    }
}

/// A contact request on `canvas`, at `steps` of Text size: Ctrl+A first shows
/// who asks, and takes the request once a frame has drawn that whole; a
/// name too long for the notice to hold whole is never taken.
fn asker_named(canvas: (u32, u32, u32), steps: u8) {
    use simplex_screen_proofs::model::asking::words;
    use simplex_screen_proofs::model::focus::{Focus, Key};
    use simplex_screen_proofs::proto::cmd::Cmd;
    nonos_toolkit::ttf::text_scale::set_steps(steps);
    let at = format!("{canvas:?} at text step {steps}");
    let mut m = states::chat_200();
    (m.focus, m.notice) = (Focus::List, "carol is connected".into());
    m.requests.push((4, "Carol at the harbour office".into()));
    m.on_key(Key::Accept);
    assert!(m.outbox.is_empty(), "{at}: taken before the asker was shown");
    assert_eq!(m.notice, words("Carol at the harbour office"), "{at}");
    shot(canvas, &m);
    m.on_key(Key::Accept);
    assert_eq!(m.outbox, [Cmd::Accept(4)], "{at}: not taken with the asker in sight");
    for name in ["carol ".repeat(200), "carolattheharbour".repeat(20)] {
        let mut m = states::chat_200();
        m.focus = Focus::List;
        m.requests.push((5, name));
        m.on_key(Key::Accept);
        shot(canvas, &m);
        m.on_key(Key::Accept);
        assert!(m.outbox.is_empty(), "{at}: taken with the asker cut");
    }
    nonos_toolkit::ttf::text_scale::set_steps(1);
}
