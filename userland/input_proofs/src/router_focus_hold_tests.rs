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

//! Keys typed across a raise. The router asks the window manager which
//! window has the focus for each press; asked while a raise was under way
//! and not answered in time, it gave the key to the window the last answer
//! named, the one the raise had just taken the focus from (booted rows
//! app-open and net-wired: the Terminal was raised and never saw what was
//! typed). A key typed while the focus is not known is now held, in order,
//! and given to the window the window manager names next, by its focus
//! notice or by an answer; never to the window before.

use nonos_libc::{INPUT_KIND_KEY_DOWN, INPUT_KIND_KEY_UP};

use crate::clients::world;
use crate::route::focus_hold::{pump, take_notice};
use crate::router_desk::*;
use crate::state::focus_hold::{line, Ended, ASK_EVERY_MS, HOLD_MAX, HOLD_MS};
use crate::state::Context;
use crate::wm_notify::{encode_notify, NOTIFY_KIND_FOCUSED, NOTIFY_KIND_OPENED, NOTIFY_LEN};

const A: u32 = 20;
const B: u32 = 21;
const WM: u32 = 9;
const K: u32 = b'k' as u32;
const I: u32 = b'i' as u32;
const L: u32 = b'l' as u32;

const DRAIN: &str = include_str!("../../capsule_input_router/src/server/drain_ipc.rs");
const RUNNER: &str = include_str!("../../capsule_input_router/src/server/runner.rs");
const SUBSCRIBE: &str = include_str!("../../capsule_input_router/src/clients/wm/subscribe.rs");

fn keys(rx: &[Rx]) -> Vec<(u32, u16, u32)> {
    rx.iter()
        .filter(|r| r.kind == INPUT_KIND_KEY_DOWN || r.kind == INPUT_KIND_KEY_UP)
        .map(|r| (r.pid, r.kind, r.code))
        .collect()
}

fn notice(kind: u32, pid: u32) -> [u8; NOTIFY_LEN] {
    let mut frame = [0u8; NOTIFY_LEN];
    encode_notify(&mut frame, kind, pid, 0x5749_4E00 | pid, 0, 0);
    frame
}

/// A desk with A and B open, A focused, and the router following the
/// notices of the window manager.
fn two_windows() -> Context {
    let mut ctx = desk(800, 600);
    window(&mut ctx, A, (0, 0, 300, 300));
    window(&mut ctx, B, (400, 0, 300, 300));
    world::set_focus(A);
    ctx.wm_notices = WM;
    ctx
}

/// The raise of B under way: the next questions go unanswered, and the
/// window manager already holds B focused.
fn raise_unanswered(n: u32) {
    world::with(|w| w.unanswered = n);
    world::set_focus(B);
}

fn tap(ctx: &mut Context, code: u32) {
    key_down(ctx, code, 0);
    key_up(ctx, code, 0);
}

#[test]
fn a_key_typed_across_a_raise_goes_to_the_raised_window_by_its_notice() {
    let mut ctx = two_windows();
    tap(&mut ctx, K);
    raise_unanswered(u32::MAX);
    tap(&mut ctx, I);
    assert_eq!(keys(&sent()), [(A, INPUT_KIND_KEY_DOWN, K), (A, INPUT_KIND_KEY_UP, K)]);
    assert!(take_notice(&mut ctx, WM, &notice(NOTIFY_KIND_FOCUSED, B)));
    assert_eq!(pump(&mut ctx), Some(Ended::Given { keys: 2, ms: 0 }));
    assert_eq!(keys(&sent()), [(B, INPUT_KIND_KEY_DOWN, I), (B, INPUT_KIND_KEY_UP, I)]);
}

#[test]
fn with_no_notice_the_window_manager_is_asked_again_and_its_answer_taken() {
    let mut ctx = two_windows();
    raise_unanswered(1);
    key_down(&mut ctx, I, 0);
    assert_eq!(pump(&mut ctx), None, "not asked again at once");
    nonos_libc::advance_ms(ASK_EVERY_MS as i64);
    assert_eq!(pump(&mut ctx), Some(Ended::Given { keys: 1, ms: ASK_EVERY_MS }));
    assert_eq!(keys(&sent()), [(B, INPUT_KIND_KEY_DOWN, I)]);
}

#[test]
fn held_keys_keep_their_order_and_their_releases() {
    let mut ctx = two_windows();
    raise_unanswered(u32::MAX);
    for code in [K, I, L, L] {
        tap(&mut ctx, code);
    }
    key_down(&mut ctx, K, 0);
    assert!(keys(&sent()).is_empty());
    take_notice(&mut ctx, WM, &notice(NOTIFY_KIND_FOCUSED, B));
    pump(&mut ctx);
    let mut want = Vec::new();
    for code in [K, I, L, L] {
        want.push((B, INPUT_KIND_KEY_DOWN, code));
        want.push((B, INPUT_KIND_KEY_UP, code));
    }
    want.push((B, INPUT_KIND_KEY_DOWN, K));
    assert_eq!(keys(&sent()), want);
    key_up(&mut ctx, K, 0);
    assert_eq!(keys(&sent()), [(B, INPUT_KIND_KEY_UP, K)], "the hold ended");
}

#[test]
fn keys_never_known_are_given_up_and_never_reach_the_old_window() {
    let mut ctx = two_windows();
    raise_unanswered(u32::MAX);
    tap(&mut ctx, I);
    let mut ended = None;
    for _ in 0..HOLD_MS / ASK_EVERY_MS {
        nonos_libc::advance_ms(ASK_EVERY_MS as i64);
        assert_eq!(ended, None, "given up before the hold ran out");
        ended = pump(&mut ctx);
    }
    assert_eq!(ended, Some(Ended::Dropped { keys: 2 }));
    assert!(keys(&sent()).is_empty(), "nothing typed anywhere");
    assert!(ctx.held_keys.is_empty());
}

#[test]
fn a_focus_notice_from_any_other_sender_is_not_one() {
    let mut ctx = two_windows();
    raise_unanswered(u32::MAX);
    key_down(&mut ctx, I, 0);
    for sender in [A, B, SHELL, 0, WM + 1] {
        assert!(!take_notice(&mut ctx, sender, &notice(NOTIFY_KIND_FOCUSED, A)), "{sender}");
    }
    ctx.wm_notices = 0;
    assert!(!take_notice(&mut ctx, WM, &notice(NOTIFY_KIND_FOCUSED, A)), "before subscribing");
    ctx.wm_notices = WM;
    assert_eq!(pump(&mut ctx), None);
    assert!(keys(&sent()).is_empty());
}

#[test]
fn other_notices_of_the_window_manager_are_taken_but_name_no_focus() {
    let mut ctx = two_windows();
    raise_unanswered(u32::MAX);
    key_down(&mut ctx, I, 0);
    assert!(take_notice(&mut ctx, WM, &notice(NOTIFY_KIND_OPENED, A)));
    assert_eq!(pump(&mut ctx), None);
    let short = &notice(NOTIFY_KIND_FOCUSED, A)[..NOTIFY_LEN - 1];
    assert!(!take_notice(&mut ctx, WM, short), "a frame of another length is a request");
    assert!(keys(&sent()).is_empty());
}

#[test]
fn no_window_focused_by_the_notice_gives_the_keys_to_the_shell() {
    let mut ctx = two_windows();
    raise_unanswered(u32::MAX);
    key_down(&mut ctx, I, 0);
    take_notice(&mut ctx, WM, &notice(NOTIFY_KIND_FOCUSED, 0));
    pump(&mut ctx);
    assert_eq!(keys(&sent()), [(SHELL, INPUT_KIND_KEY_DOWN, I)]);
}

#[test]
fn the_router_follows_the_focus_from_the_notices() {
    let mut ctx = two_windows();
    take_notice(&mut ctx, WM, &notice(NOTIFY_KIND_FOCUSED, B));
    assert_eq!(ctx.last_focus_pid, B);
    assert!(ctx.held_keys.is_empty(), "nothing held when nothing waits");
    assert_eq!(pump(&mut ctx), None);
}

#[test]
fn the_hold_is_bounded_and_keeps_the_keys_typed_first() {
    let mut ctx = two_windows();
    raise_unanswered(u32::MAX);
    let codes: Vec<u32> = (0..HOLD_MAX as u32 + 3).map(|i| 0x30 + i).collect();
    for &code in &codes {
        key_down(&mut ctx, code, 0);
    }
    take_notice(&mut ctx, WM, &notice(NOTIFY_KIND_FOCUSED, B));
    assert_eq!(pump(&mut ctx), Some(Ended::Given { keys: HOLD_MAX, ms: 0 }));
    let want: Vec<_> = codes[..HOLD_MAX].iter().map(|&c| (B, INPUT_KIND_KEY_DOWN, c)).collect();
    assert_eq!(keys(&sent()), want);
}

#[test]
fn an_answered_question_keeps_the_key_straight_to_the_focus() {
    let mut ctx = two_windows();
    world::set_focus(B);
    key_down(&mut ctx, I, 0);
    assert_eq!(keys(&sent()), [(B, INPUT_KIND_KEY_DOWN, I)]);
    assert!(ctx.held_keys.is_empty());
}

#[test]
fn the_line_names_the_count_and_the_end_never_the_key() {
    let mut out = [0u8; 96];
    let n = line(Ended::Given { keys: 3, ms: 120 }, &mut out);
    assert_eq!(
        &out[..n],
        b"[INPUT] focus not answered: 3 keys held 120 ms, given to the window focused then\n"
    );
    let n = line(Ended::Dropped { keys: 12 }, &mut out);
    assert_eq!(&out[..n], b"[INPUT] focus not answered: 12 keys not delivered\n");
}

#[test]
fn notices_are_taken_before_a_request_is_read_and_the_hold_moved_each_pass() {
    let take = DRAIN.find("focus_hold::take_notice(ctx, sender_pid,").expect("notice taken");
    assert!(take < DRAIN.find("match parse(").expect("request read"), "taken first");
    let pass = &RUNNER[RUNNER.find("    loop {").expect("loop")..];
    let drain = pass.find("drain_ipc(&mut ctx").expect("drained");
    assert!(drain < pass.find("hold_on(&mut ctx);").expect("held keys moved"));
    assert!(pass.contains("watch_wm(&mut ctx);"), "the subscription kept");
    assert!(RUNNER.contains("debug_line_if_held(&line[..n])"));
    assert!(SUBSCRIBE.contains("OP_LIFECYCLE_SUBSCRIBE"));
}
