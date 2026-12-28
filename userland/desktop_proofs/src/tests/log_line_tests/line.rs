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

//! A line tag and newline, and finding it in the log.

use nonos_app_skeleton::log_line::Line;

/* The Terminal `log` filter (capsule_terminal builtin/log.rs). */
fn found_by(log: &[u8], word: &[u8]) -> Vec<Vec<u8>> {
    log.split(|&b| b == b'\n')
        .filter(|l| !l.is_empty())
        .filter(|l| l.windows(word.len()).any(|w| w.eq_ignore_ascii_case(word)))
        .map(<[u8]>::to_vec)
        .collect()
}

#[test]
fn a_line_is_tagged_and_ends_in_its_newline() {
    let line = Line::new(b"LAUNCH")
        .text(b"Calculator did not open: busy, try again (spawn answer ")
        .num(-16)
        .text(b")");
    assert_eq!(
        line.bytes(),
        b"[LAUNCH] Calculator did not open: busy, try again (spawn answer -16)\n"
    );
}

#[test]
fn log_area_finds_the_line_and_only_it() {
    let mut ring = Vec::new();
    ring.extend_from_slice(b"[SPAWN] name=app.calculator.1 pid=0x2A\n");
    ring.extend_from_slice(
        Line::new(b"LAUNCH").text(b"Calculator did not open: no window in 30 s").bytes(),
    );
    ring.extend_from_slice(
        Line::new(b"APP-FAIL")
            .text(b"Calculator: no window: wm open failed; the app ends (exit ")
            .num(3)
            .text(b")")
            .bytes(),
    );
    assert_eq!(
        found_by(&ring, b"launch"),
        [b"[LAUNCH] Calculator did not open: no window in 30 s".to_vec()]
    );
    assert_eq!(
        found_by(&ring, b"app-fail"),
        [b"[APP-FAIL] Calculator: no window: wm open failed; the app ends (exit 3)".to_vec()]
    );
}

#[test]
fn a_refused_window_step_names_the_app_the_step_and_its_errno() {
    use nonos_app_skeleton::log_line::refused;
    assert_eq!(
        refused(b"City", b"surface register", -12).bytes(),
        b"[APP] City: surface register refused: errno 12\n"
    );
    assert_eq!(
        refused(b"City", b"surface share", 0).bytes(),
        b"[APP] City: surface share refused: errno 0\n"
    );
    let found = found_by(refused(b"Files", b"surface share", -1).bytes(), b"[APP]");
    assert_eq!(found, vec![b"[APP] Files: surface share refused: errno 1".to_vec()]);
}

#[test]
fn a_shown_window_names_the_app_and_its_size() {
    use nonos_app_skeleton::log_line::shown;
    let line = shown(b"File Manager", (1916, 994));
    assert_eq!(line.bytes(), b"[APP] File Manager: first frame at 1916x994\n");
}

#[test]
fn an_open_says_when_it_was_asked_and_when_its_window_came() {
    use nonos_app_skeleton::log_line::{asked, window_open};
    assert_eq!(asked(b"Settings").bytes(), b"[APP] Settings: asked to open\n");
    assert_eq!(
        window_open(b"Settings", (1280, 800)).bytes(),
        b"[APP] Settings: window open at 1280x800\n"
    );
}

#[test]
fn a_raised_window_names_the_app_and_the_shell_says_it_only_on_a_raise() {
    use nonos_app_skeleton::log_line::raised;
    assert_eq!(raised(b"Terminal").bytes(), b"[APP] Terminal: window raised\n");
    let launch =
        include_str!("../../../../capsule_desktop_shell/src/server/handlers/launcher_launch.rs");
    let at = launch.find("if launcher_request::focus_app(ctx, index) == LaunchOutcome::Focused {");
    let branch = &launch[at.expect("the raise branch")..];
    let branch = &branch[..branch.find("        return;\n    }").expect("its return")];
    assert!(branch.contains("let _ = log(&raised(app.label));"), "{branch}");
    assert_eq!(
        launch.matches("raised(app.label)").count(),
        1,
        "said on the raise alone, not on an open"
    );
}
