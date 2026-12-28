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

//! The first frame of a window, on a model clock: each peer either answers
//! at once or is silent, and a silent one costs what the app waits for it
//! (setup/patience.rs, the kernel's reply budget, the policy client's own).
//! The order is the one the app runs (runner/boot_steps.rs). No peer the
//! frame is not drawn with may hold it back more than a second; without the
//! window manager or the compositor there is no window to draw in at all.

use nonos_app_skeleton::runner::boot_steps::{bring_up, Steps, Up};
use nonos_app_skeleton::setup::patience::{
    CALL_BUDGET_MS, INPUT_SUBSCRIBE, SCENE_SUBMIT, WINDOW_OPEN,
};

/// What one policy read waits (policy_client call.rs REPLY_TIMEOUT_MS).
const POLICY_READ_MS: u64 = 200;
/// The fields the theme reads when the policy store answers.
const THEME_READS: u64 = 4;
const LIMIT_MS: u64 = 1_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Peer {
    Wm,
    Compositor,
    InputRouter,
    Policy,
}

#[derive(Default)]
struct Model {
    silent: Vec<Peer>,
    /// Peers the image does not start: the lookup finds no name, at once
    /// (the kernel's service lookup never waits for one to register).
    absent: Vec<Peer>,
    /// Calls that waited out a reply budget.
    waits: u32,
    now: u64,
    shown_at: Option<u64>,
    calls: Vec<&'static str>,
    /// What the app reads for itself, on a store this slow (Files listing a
    /// folder, Music its library, Settings its stored values).
    own_ms: u64,
}

impl Model {
    fn quiet(peers: &[Peer]) -> Self {
        Model { silent: peers.to_vec(), ..Model::default() }
    }
    fn is(&self, p: Peer) -> bool {
        self.silent.contains(&p)
    }
    /// One call to `p`: none when it is absent, at once when it answers,
    /// or the whole reply budget when it is silent.
    fn call(&mut self, p: Peer) -> bool {
        if self.absent.contains(&p) {
            false
        } else if self.is(p) {
            self.now += CALL_BUDGET_MS;
            self.waits += 1;
            false
        } else {
            self.now += 1;
            true
        }
    }
}

impl Steps for Model {
    fn fit(&mut self) {
        self.calls.push("fit");
        if self.call(Peer::Compositor) {
            let _ = self.call(Peer::Wm);
        }
    }
    fn open(&mut self) -> Result<(), &'static str> {
        self.calls.push("open");
        if self.is(Peer::Wm) {
            self.now += WINDOW_OPEN.ceiling_ms();
            return Err("wm open failed");
        }
        self.now += 1;
        if self.is(Peer::Compositor) {
            self.now += SCENE_SUBMIT.ceiling_ms();
            return Err("scene submit failed");
        }
        self.now += 1;
        Ok(())
    }
    fn theme(&mut self) {
        self.calls.push("theme");
        if self.absent.contains(&Peer::Policy) {
            return;
        }
        if self.is(Peer::Policy) {
            self.waits += 1;
        }
        self.now += if self.is(Peer::Policy) { POLICY_READ_MS } else { THEME_READS };
    }
    fn first_frame(&mut self) -> bool {
        self.calls.push("paint");
        self.call(Peer::Compositor)
    }
    fn shown(&mut self, primed: bool) {
        self.calls.push("shown");
        if primed {
            self.shown_at = Some(self.now);
        }
    }
    fn raise(&mut self) {
        self.calls.push("raise");
        let _ = self.call(Peer::Wm);
    }
    fn settle(&mut self) {
        self.calls.push("settle");
        self.now += self.own_ms;
    }
    fn subscribe(&mut self) -> bool {
        self.calls.push("subscribe");
        if self.absent.contains(&Peer::InputRouter) {
            return false;
        }
        if self.is(Peer::InputRouter) {
            self.waits += 1;
            self.now += INPUT_SUBSCRIBE.ceiling_ms();
            return false;
        }
        self.now += 1;
        true
    }
}

#[test]
fn every_peer_answering_shows_the_frame_at_once() {
    let mut m = Model::default();
    assert_eq!(bring_up(&mut m), Ok(Up { primed: true, input_ready: true }));
    assert!(m.shown_at.unwrap() < 20, "{:?}", m.shown_at);
}

#[test]
fn a_silent_peer_the_frame_is_not_drawn_with_holds_it_a_second_at_most() {
    for p in [Peer::InputRouter, Peer::Policy] {
        let mut m = Model::quiet(&[p]);
        let up = bring_up(&mut m).expect("a window");
        assert!(up.primed, "{p:?}");
        let at = m.shown_at.expect("shown");
        assert!(at <= LIMIT_MS, "{p:?} held the first frame {at} ms");
    }
}

#[test]
fn both_silent_together_still_hold_it_a_second_at_most() {
    let mut m = Model::quiet(&[Peer::InputRouter, Peer::Policy]);
    assert!(bring_up(&mut m).unwrap().primed);
    assert!(m.shown_at.unwrap() <= LIMIT_MS);
}

#[test]
fn a_silent_input_router_is_heard_after_the_frame_and_asked_once() {
    let mut m = Model::quiet(&[Peer::InputRouter]);
    assert_eq!(bring_up(&mut m), Ok(Up { primed: true, input_ready: false }));
    assert_eq!(m.calls.iter().filter(|c| **c == "subscribe").count(), 1);
}

#[test]
fn the_frame_comes_before_the_raise_and_the_subscription() {
    let mut m = Model::default();
    bring_up(&mut m).unwrap();
    assert_eq!(m.calls, ["fit", "open", "theme", "paint", "shown", "raise", "subscribe", "settle"]);
}

#[test]
fn without_the_window_manager_or_the_compositor_no_frame_is_said() {
    for p in [Peer::Wm, Peer::Compositor] {
        let mut m = Model::quiet(&[p]);
        assert!(bring_up(&mut m).is_err(), "{p:?}");
        assert_eq!(m.shown_at, None);
        assert!(!m.calls.contains(&"subscribe"), "nothing after a window that never opened");
    }
}

#[test]
fn what_the_app_reads_for_itself_never_holds_the_first_frame() {
    let mut m = Model { own_ms: 40_000, ..Model::default() };
    assert!(bring_up(&mut m).unwrap().primed);
    assert!(m.shown_at.unwrap() < 20, "{:?}", m.shown_at);
    assert!(m.now >= 40_000, "it was still read, after the frame");
}

#[test]
fn every_service_the_frame_is_not_drawn_with_absent_shows_it_after_no_wait() {
    let mut m = Model { absent: vec![Peer::InputRouter, Peer::Policy], ..Model::default() };
    assert_eq!(bring_up(&mut m), Ok(Up { primed: true, input_ready: false }));
    assert_eq!(m.waits, 0);
    assert!(m.shown_at.unwrap() < 20, "{:?}", m.shown_at);
}

#[test]
fn a_silent_service_after_the_frame_waits_only_after_it() {
    let mut m = Model::quiet(&[Peer::InputRouter]);
    bring_up(&mut m).unwrap();
    assert_eq!(m.waits, 1, "the subscription, once, and after the frame");
    assert!(m.shown_at.unwrap() < 20);
}

/// City and MdView, which no host crate can build whole: the art of the
/// street is decoded, and the page read, only once the first frame is up;
/// and About and Install hand their reads to the same step.
#[test]
fn apps_no_host_crate_builds_leave_their_slow_work_to_after_the_first_frame() {
    let city = include_str!("../../../capsule_city/src/city/app.rs");
    let new = &city[city.find("pub fn new() -> CityApp").expect("new")..];
    let new = &new[..new.find("\n    }\n").expect("end of new")];
    assert!(!new.contains("Scene::new()"), "the art is not decoded to open");
    assert!(new.contains("scene: None,"));
    let window = include_str!("../../../capsule_city/src/city/window.rs");
    assert!(
        window.contains("fn after_first_frame(&mut self) -> bool {\n        let _ = self.scene();")
    );
    let md = include_str!("../../../capsule_mdview/src/mdview/app.rs");
    assert!(
        md.contains("let reloaded = self.settled && self.doc.ensure();"),
        "no read in the first paint"
    );
    assert!(md.contains("fn after_first_frame(&mut self) -> bool {\n        self.settled = true;"));
    assert!(md.contains("            settled: false,"));
    // About and Install, whose states a host crate drives: the app hands the
    // reads to the skeleton's step after the first frame.
    let about = include_str!("../../../capsule_about/src/about/app.rs");
    assert!(
        about.contains("fn after_first_frame(&mut self) -> bool {\n        self.state.sample();")
    );
    let install = include_str!("../../../capsule_install/src/install/app.rs");
    assert!(install
        .contains("fn after_first_frame(&mut self) -> bool {\n        self.state.read_boot();"));
}

/// An app kept after its window closed says the first frame of the next one
/// it opens too, each window once, and none before a frame is up.
#[test]
fn each_window_of_one_process_says_its_first_frame_once() {
    let said = nonos_app_skeleton::runner::first_shown::Said::new();
    for _ in 0..2 {
        said.opened();
        assert_eq!([false, true, true].map(|primed| said.due(primed)), [false, true, false]);
    }
}
