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

//! A Terminal opening an app by its name: only a Terminal with a window on
//! the desktop is answered, and the launch goes through the shell's own
//! paths, an installed app's consent prompt included.

const MOD: &str =
    include_str!("../../../capsule_desktop_shell/src/server/handlers/launch_by_name/mod.rs");
const SENDER: &str =
    include_str!("../../../capsule_desktop_shell/src/server/handlers/launch_by_name/sender.rs");
const LIST: &str =
    include_str!("../../../capsule_desktop_shell/src/server/handlers/launch_by_name/list.rs");
const LAUNCH: &str =
    include_str!("../../../capsule_desktop_shell/src/server/handlers/launch_by_name/launch.rs");
const TARGETS: &str =
    include_str!("../../../capsule_desktop_shell/src/server/handlers/launch_by_name/targets.rs");
const INSTALLED: &str =
    include_str!("../../../capsule_desktop_shell/src/server/handlers/launch_by_name/installed.rs");

#[test]
fn only_a_terminal_with_a_window_here_is_answered() {
    // The rule itself runs in sender_tests; here, that the shell feeds
    // it its own windows and the registry's live Terminal instances.
    assert!(SENDER.contains("let windows = ctx.taskbar.windows.iter().map(|w| w.pid);"));
    assert!(SENDER
        .contains("may_ask(sender, windows, |pid| each_live_pid(TERMINAL, |live| live == pid))"));
    // Each handler asks first, and refuses before reading the body.
    for (name, src) in [("list", LIST), ("launch", LAUNCH)] {
        let body = src.split("pub fn handle(").nth(1).expect(name);
        let ask = body.find("if !from_terminal_window(ctx, sender_pid) {").expect(name);
        let refuse = body.find("respond::status(sender_pid, req, E_PERM, tx)").expect(name);
        let read = body.find("read_").expect(name);
        assert!(ask < refuse && refuse < read, "{name}: asked and refused before the body is read");
    }
    assert!(MOD.contains("a headless nsh session included, is refused with E_PERM"));
}

#[test]
fn a_launch_takes_the_shells_own_paths_and_its_consent() {
    // An open app is raised as the Go menu raises it, else opened as the
    // menus open it, which says on screen the line the reply carries.
    assert!(TARGETS.contains("if let GoStep::Focus(i) = go_step(&ctx.taskbar, Some(index)) {"));
    assert!(TARGETS.contains("crate::apps_off::open_said(ctx, app.service)"));
    assert!(TARGETS.contains("(LaunchOutcome::Failed, Some(line)) => (Status::Refused, line),"));
    // An installed app is never opened by name alone: its consent is asked.
    let installed = INSTALLED.split("fn installed(").nth(1).expect("installed");
    assert!(installed.contains("ctx.pending.pending_consent = Some(name);"));
    assert!(installed.contains("(Status::AwaitingConsent, words)"));
    assert!(!installed.contains("installed_launch"), "no launch without the consent");
    // A label the list does not hold opens nothing.
    assert!(LAUNCH.contains("(Status::Refused, NOT_LAUNCHABLE.to_vec())"));
}

#[test]
fn the_list_is_answered_whole_in_a_frame_of_its_own_size() {
    assert!(LIST.contains("let mut reply = vec![0u8; LIST_REPLY_MAX];"));
    assert!(LIST.contains("let mut frame = vec![0u8; HDR_LEN + STATUS_LEN + n];"));
    assert!(LIST.contains("if held == Some(generation) {"));
}
