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

//! Job control in the whole Terminal on the host: Ctrl+Z, `fg`, `bg` and
//! `jobs` each answer in plain words, a job that ends behind the prompt is
//! said once, and closing a tab ends what it paused. `seq` pauses by not
//! being stepped; a program the Terminal started is one the libc stand-in
//! names a child (`host_child`), stopped, continued and killed as the
//! kernel would.

use demo_screen_proofs::job_probe::{
    fed, in_front, job, jobs, last_status, lines, put_behind, put_in_front,
};
use demo_screen_proofs::term::Terminal;
use nonos_app_skeleton::{
    App, InputEvent, InputKind, PaintBuffer, KEY_BACKSPACE, KEY_ENTER, MOD_CTRL, MOD_SHIFT,
};
use nonos_libc::{host_child, host_child_calls, host_child_state, show, JOB_CONTINUE, JOB_STOP};

const W: u32 = 1920;
const H: u32 = 1080;
const SIGTERM: u64 = 15;
const SEQ: &str = "seq 1 1000000";

fn key(code: u32, flags: u16) -> InputEvent {
    InputEvent {
        kind: InputKind::KeyDown,
        flags,
        code,
        x: 0,
        y: 0,
        delta_x: 0,
        delta_y: 0,
        timestamp_ns: 0,
    }
}

fn ticks(t: &mut Terminal, n: usize) {
    (0..n).for_each(|_| _ = t.on_tick());
}

/// A Terminal at its prompt, painted once so its screen has its size.
fn opened() -> Terminal {
    show(W, H, "driver.virtio_gpu0");
    let mut t = Terminal::new();
    t.on_event(key(u32::from(b'x'), 0));
    t.on_event(key(KEY_BACKSPACE, 0));
    ticks(&mut t, 4);
    let mut px = vec![0u32; (W * H) as usize];
    t.paint(&mut PaintBuffer { pixels: &mut px, stride_words: W, width: W, height: H });
    t
}

/// Type `line` and press Enter.
fn run(t: &mut Terminal, line: &str) {
    line.bytes().for_each(|b| _ = t.on_event(key(u32::from(b), 0)));
    t.on_event(key(KEY_ENTER, 0));
}

fn ctrl(t: &mut Terminal, c: u8) {
    t.on_event(key(u32::from(c), MOD_CTRL));
}

fn count(t: &Terminal, line: &str) -> usize {
    lines(t).iter().filter(|l| l.as_str() == line).count()
}

/// The line is there; the panic shows every line when it is not.
fn said(t: &Terminal, line: &str) {
    assert!(count(t, line) > 0, "no {line:?} in {:#?}", lines(t));
}

fn state_of(t: &Terminal, id: u32) -> Option<&'static str> {
    job(t, id).map(|j| j.0)
}

/// A program the Terminal started, as the job its tab holds, in front.
fn program(t: &mut Terminal, pid: u32, cmd: &str) -> u32 {
    host_child(u64::from(pid));
    put_in_front(t, cmd, Some(pid))
}

#[test]
fn ctrl_z_pauses_a_job_in_front_and_gives_the_prompt_back() {
    let mut t = opened();
    run(&mut t, SEQ);
    ticks(&mut t, 3);
    assert!(in_front(&t));
    ctrl(&mut t, b'z');
    said(&t, "^Z");
    said(
        &t,
        "[1] Paused: seq 1 1000000. Type fg 1 to bring it back, or bg 1 to let it run behind.",
    );
    assert_eq!(state_of(&t, 1), Some("paused"));
    assert!(!in_front(&t), "the prompt is back");
    assert_eq!(last_status(&t), 148);
    // Paused, it prints nothing more.
    let before = fed(&t);
    ticks(&mut t, 20);
    assert_eq!(fed(&t), before, "a paused job printed");
    run(&mut t, "jobs");
    said(&t, "[1] Paused seq 1 1000000");
}

#[test]
fn bg_lets_a_paused_job_run_behind_and_fg_brings_it_back() {
    let mut t = opened();
    run(&mut t, SEQ);
    ticks(&mut t, 2);
    ctrl(&mut t, b'z');
    run(&mut t, "bg");
    said(&t, "[1] seq 1 1000000 runs on behind the prompt.");
    assert_eq!(state_of(&t, 1), Some("running"));
    assert!(!in_front(&t), "it runs behind; the prompt stays");
    let before = fed(&t);
    ticks(&mut t, 3);
    assert!(fed(&t) > before, "running behind, it prints");
    run(&mut t, "bg 1");
    said(&t, "bg: job 1 is already running behind the prompt.");
    run(&mut t, "jobs");
    said(&t, "[1] Running behind seq 1 1000000");
    run(&mut t, "fg %1");
    said(&t, "[1] seq 1 1000000");
    assert!(in_front(&t));
    // Paused again in front, then stopped: Ctrl+C says so, and no Done.
    ctrl(&mut t, b'z');
    assert_eq!(state_of(&t, 1), Some("paused"));
    run(&mut t, "fg 1");
    ctrl(&mut t, b'c');
    ticks(&mut t, 4);
    said(&t, "Stopped seq.");
    assert_eq!(count(&t, "[1] Done seq 1 1000000"), 0);
    assert_eq!(jobs(&t), 0);
}

#[test]
fn a_job_that_ends_behind_the_prompt_is_said_once() {
    let mut t = opened();
    run(&mut t, "seq 1 300 &");
    ticks(&mut t, 30);
    run(&mut t, "jobs");
    ticks(&mut t, 30);
    run(&mut t, "true");
    ticks(&mut t, 10);
    assert_eq!(count(&t, "[1] Done seq 1 300"), 1, "{:#?}", lines(&t));
    run(&mut t, "jobs");
    said(&t, "No jobs. A command ending in & runs behind the prompt; Ctrl+Z pauses one in front.");
}

#[test]
fn fg_and_bg_say_plainly_what_they_cannot_do() {
    let mut t = opened();
    for (line, answer) in [
        ("fg", "fg: there is no job to bring back. jobs lists them."),
        ("bg", "bg: there is no job to bring back. jobs lists them."),
        ("fg 9", "fg: there is no job 9. jobs lists them."),
        ("bg two", "bg: a job is named by its number, as jobs lists it: bg 1"),
    ] {
        run(&mut t, line);
        said(&t, answer);
        assert_eq!(last_status(&t), 1, "{line}");
    }
}

#[test]
fn ctrl_z_on_a_job_that_cannot_pause_says_why_and_leaves_it_in_front() {
    let mut t = opened();
    let id = put_in_front(&mut t, "tidy up", None);
    ctrl(&mut t, b'z');
    said(&t, "Ctrl+Z: tidy up can't be paused: it is ending. Ctrl+C stops it.");
    assert!(in_front(&t), "it is still in front");
    assert_eq!(state_of(&t, id), Some("running"));
    ticks(&mut t, 2);
    assert!(!in_front(&t), "it ended in front, as it would have");
}

#[test]
fn a_program_is_stopped_and_continued_by_the_kernel() {
    let mut t = opened();
    let id = program(&mut t, 4242, "count");
    ctrl(&mut t, b'z');
    assert_eq!(host_child_calls(), [(4242, "job", JOB_STOP)]);
    assert_eq!(host_child_state(4242), Some((true, false)));
    said(
        &t,
        &format!(
            "[{id}] Paused: count. Type fg {id} to bring it back, or bg {id} to let it run behind."
        ),
    );
    ticks(&mut t, 5);
    assert_eq!(state_of(&t, id), Some("paused"), "a paused program is still there");
    run(&mut t, "bg");
    assert_eq!(host_child_calls(), [(4242, "job", JOB_CONTINUE)]);
    assert_eq!(host_child_state(4242), Some((false, false)));
    run(&mut t, "fg");
    assert!(in_front(&t));
}

#[test]
fn a_program_killed_while_paused_is_said_once() {
    let mut t = opened();
    let id = program(&mut t, 4343, "count");
    ctrl(&mut t, b'z');
    let _ = nonos_libc::mk_kill(4343, SIGTERM);
    ticks(&mut t, 10);
    assert_eq!(count(&t, &format!("[{id}] Ended with status 143: count")), 1, "{:#?}", lines(&t));
    assert!(job(&t, id).is_none());
}

#[test]
fn closing_a_tab_ends_the_programs_it_paused_and_ran_behind() {
    let mut t = opened();
    // A second tab, so closing this one leaves the window.
    t.on_event(key(u32::from(b'T'), MOD_CTRL | MOD_SHIFT));
    let paused = program(&mut t, 5001, "count");
    ctrl(&mut t, b'z');
    let behind = program(&mut t, 5002, "serve");
    put_behind(&mut t, behind);
    let _ = host_child_calls();
    assert_eq!(state_of(&t, paused), Some("paused"));
    t.on_event(key(u32::from(b'W'), MOD_CTRL | MOD_SHIFT));
    let mut killed = host_child_calls();
    killed.sort();
    assert_eq!(killed, [(5001, "kill", SIGTERM), (5002, "kill", SIGTERM)]);
    assert_eq!(host_child_state(5001).map(|s| s.1), Some(true), "the paused one ended");
    assert_eq!(host_child_state(5002).map(|s| s.1), Some(true), "the one behind ended");
}
