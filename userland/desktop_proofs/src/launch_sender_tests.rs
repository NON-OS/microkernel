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
//! Who may ask for the launch list or a launch, run against the senders an
//! attacker would try first: pid 0, a Terminal with no window (a headless
//! nsh session), another app with a window, and a pid that is neither.

use crate::shell_launch_sender::may_ask;

const TERMINAL: u32 = 0x3B;
const CALCULATOR: u32 = 0x36;
const HEADLESS: u32 = 0x50;

fn terminal(pid: u32) -> bool {
    pid == TERMINAL || pid == HEADLESS
}

#[test]
fn a_terminal_with_a_window_here_may_ask() {
    assert!(may_ask(TERMINAL, [CALCULATOR, TERMINAL].into_iter(), terminal));
    assert!(may_ask(TERMINAL, [TERMINAL].into_iter(), terminal), "its window alone");
}

#[test]
fn a_terminal_with_no_window_here_is_refused() {
    assert!(!may_ask(HEADLESS, [TERMINAL, CALCULATOR].into_iter(), terminal));
    assert!(!may_ask(TERMINAL, core::iter::empty(), terminal), "no windows at all");
}

#[test]
fn another_app_with_a_window_is_refused() {
    assert!(!may_ask(CALCULATOR, [CALCULATOR, TERMINAL].into_iter(), terminal));
}

#[test]
fn pid_zero_is_refused_whatever_else_is_said() {
    assert!(!may_ask(0, [0, TERMINAL].into_iter(), |_| true));
}

#[test]
fn no_window_means_the_process_registry_is_not_asked() {
    // The Terminal check looks pids up in the registry; a sender with no
    // window here never costs one.
    let never = |_: u32| -> bool { panic!("asked about a sender with no window") };
    assert!(!may_ask(HEADLESS, [TERMINAL].into_iter(), never));
    assert!(!may_ask(0, [0].into_iter(), never));
}
