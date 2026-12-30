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

//! The panel of the sealed suite awaiting approval takes Y only once a
//! frame drew the suite's name whole: drawn in the window, a yes is taken;
//! a frame begun and the panel not drawn, or drawn past the window's foot,
//! a yes waits; a refusal is taken always. What the last frame drew is one
//! flag for the process, so the test runs itself again in a process of its
//! own, beside no other drawing.

use std::process::Command;

use nonos_app_skeleton::PaintBuffer;
use nonos_city::City;

use super::city::hud::approvals::{height, named, paint, takes, unseen};

const ALONE: &str = "CITY_HUD_APPROVALS_ALONE";

#[test]
fn a_yes_waits_for_the_suite_drawn_whole() {
    if std::env::var_os(ALONE).is_none() {
        let me = std::env::current_exe().expect("the test binary's path");
        let name = "approvals_named::a_yes_waits_for_the_suite_drawn_whole";
        let run = Command::new(me).args([name, "--exact"]).env(ALONE, "1").output();
        let run = run.expect("the test binary runs again");
        let said = String::from_utf8_lossy(&run.stdout);
        assert!(run.status.success() && said.contains("1 passed"), "{said}");
        return;
    }
    let mut city = City::new();
    city.hall.pending.insert([1; 32], String::from("suite.render-proofs"));
    let (w, h) = (1280u32, 720u32);
    let mut px = vec![0u32; (w * h) as usize];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    unseen();
    assert!(!takes(true) && takes(false), "nothing drawn: only a refusal");
    paint(&mut fb, &city, 0, 0);
    assert!(named() && takes(true), "drawn whole: a yes is taken");
    unseen();
    assert!(!takes(true), "a new frame that has not drawn it");
    let past = h - height(&city, 300) / 2;
    paint(&mut fb, &city, 0, past);
    assert!(!takes(true), "drawn past the foot of the window");
}
