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

//! The box capsule's rule (capsule_linux/src/linux/box_only.rs), held with
//! the feature off and on: every run names its box first, the capsule
//! installs and removes nothing, starts nothing its caller did not name, and
//! carries neither the built-in BusyBox nor the window frame.

#[path = "../../../capsule_linux/src/linux/box_only.rs"]
mod box_only;

use box_only::{refuses, ON, WHY};

const LINUX: &str = "../capsule_linux/src/linux/";

fn flat(rel: &str) -> String {
    let text = std::fs::read_to_string(format!("{LINUX}{rel}")).unwrap();
    text.split_whitespace().collect()
}

#[test]
fn the_box_capsule_refuses_a_run_that_names_no_box() {
    assert!(refuses(true, None), "no words at all");
    assert!(refuses(true, Some(b"python3")), "a program with no box before it");
    assert!(refuses(true, Some(b"--boxes")), "only the exact word");
    assert!(!refuses(true, Some(b"--box")));
    for first in [None, Some(&b"python3"[..]), Some(b"--box")] {
        assert!(!refuses(false, first), "capsule_linux itself runs without a box");
    }
    assert!(std::str::from_utf8(WHY).unwrap().contains("--box <box> <program>"));
}

#[test]
fn the_rule_is_on_only_in_a_box_build() {
    assert_eq!(ON, cfg!(feature = "box-only"));
}

#[test]
fn the_refusal_comes_before_any_box_is_armed() {
    let t = flat("terminal_box.rs");
    let refuse = "ifsuper::box_only::refuses(super::box_only::ON,first){say(super::box_only::WHY);returnNone;}";
    let (at, arm) = (t.find(refuse).expect("the refusal"), t.find("boxed::arm(").expect("the arm"));
    assert!(at < arm);
}

#[test]
fn the_box_capsule_installs_removes_and_starts_nothing_else() {
    let start = flat("start.rs");
    assert!(start.contains("request_install::install_request().filter(|_|!super::box_only::ON)"));
    assert!(start.contains("request::uninstall_request().filter(|_|!super::box_only::ON)"));
    let source = flat("source.rs");
    let (asked, stop) = (
        source.find("terminal::requested(MAX_IMAGE)").unwrap(),
        source
            .find("ifsuper::box_only::ON{super::say::say(super::box_only::WHY);returnNone;}")
            .unwrap(),
    );
    assert!(asked < stop, "the caller's words, then nothing else");
    assert!(stop < source.find("run_request()").unwrap(), "before a store run");
}

#[test]
fn the_box_capsule_carries_no_busybox_and_no_frame() {
    let built = flat("built_in.rs");
    assert!(built.contains("#[cfg(feature=\"box-only\")]staticBUILT_IN:&[u8]=&[];"));
    assert!(built.contains("ifBUILT_IN.is_empty(){returnNone;}"));
    let paint = flat("wayland/present/frame/paint.rs");
    assert!(paint.contains("#[cfg(not(feature=\"box-only\"))]ifchrome{"));
}
