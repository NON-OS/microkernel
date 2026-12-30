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
//! Held keys the router gives up are counted and told to the shell, which
//! says them; the router writes no log. A key held past HOLD_MS or past the
//! room of the hold is given up, never sent to an older answer, and the
//! shell hears how many, once for each hold that ended. A focus notice the
//! window manager sends as the question for the key times out is taken in
//! the next pass of the router before the hold is pumped, and it alone gives
//! the held keys to the window it names.

use nonos_libc::{INPUT_KIND_KEY_DOWN, INPUT_KIND_KEY_UP};

use crate::clients::world;
use crate::route::focus_hold::{pump, take_notice};
use crate::router_desk::*;
use crate::shell_router_notice::{
    is_idle_lock, is_keys_given_up, is_notice, keys_given_up, keys_said_at,
};
use crate::state::focus_hold::{Ended, ASK_EVERY_MS, HOLD_MAX, HOLD_MS};
use crate::state::Context;
use crate::wm_notify::{encode_notify, NOTIFY_KIND_FOCUSED, NOTIFY_LEN};

const A: u32 = 20;
const B: u32 = 21;
const WM: u32 = 9;
const I: u32 = b'i' as u32;

const RUNNER: &str = include_str!("../../capsule_input_router/src/server/runner.rs");

fn two_windows() -> Context {
    let mut ctx = desk(800, 600);
    window(&mut ctx, A, (0, 0, 300, 300));
    window(&mut ctx, B, (400, 0, 300, 300));
    world::set_focus(A);
    ctx.wm_notices = WM;
    ctx
}

fn raise_unanswered() {
    world::with(|w| w.unanswered = u32::MAX);
    world::set_focus(B);
}

/// The frames sent to the shell that are notices of keys given up.
fn told(frames: &[(u32, Vec<u8>)]) -> Vec<(u32, u32)> {
    frames
        .iter()
        .filter(|(pid, f)| *pid == SHELL && is_keys_given_up(f))
        .map(|(_, f)| keys_given_up(f))
        .collect()
}

fn expire(ctx: &mut Context) -> Option<Ended> {
    let mut ended = None;
    for _ in 0..HOLD_MS / ASK_EVERY_MS {
        nonos_libc::advance_ms(ASK_EVERY_MS as i64);
        ended = ended.or(pump(ctx));
    }
    ended
}

#[test]
fn keys_given_up_are_told_to_the_shell_as_a_count() {
    let mut ctx = two_windows();
    raise_unanswered();
    key_down(&mut ctx, I, 0);
    key_up(&mut ctx, I, 0);
    assert_eq!(expire(&mut ctx), Some(Ended::Dropped { keys: 2 }));
    let frames = nonos_libc::take_sent();
    assert_eq!(told(&frames), vec![(2, 2)]);
    for (pid, f) in &frames {
        assert!(*pid == SHELL, "no key and no notice to a window");
        assert!(!is_notice(f) && !is_idle_lock(f), "read as no other notice");
        let kind = u16::from_le_bytes([f[8], f[9]]);
        assert!(kind != INPUT_KIND_KEY_DOWN && kind != INPUT_KIND_KEY_UP, "no key is sent");
    }
    // A second hold given up: told how many now and in all.
    key_down(&mut ctx, I, 0);
    let _ = expire(&mut ctx);
    assert_eq!(told(&nonos_libc::take_sent()), vec![(1, 3)]);
    assert_eq!(pump(&mut ctx), None);
    assert!(told(&nonos_libc::take_sent()).is_empty(), "told once a hold");
}

#[test]
fn keys_past_the_room_of_the_hold_are_counted_and_told_when_it_ends() {
    let mut ctx = two_windows();
    raise_unanswered();
    for i in 0..HOLD_MAX as u32 + 3 {
        key_down(&mut ctx, 0x30 + i, 0);
    }
    assert!(told(&nonos_libc::take_sent()).is_empty(), "nothing told while held");
    take_notice(&mut ctx, WM, &notice(B));
    assert_eq!(pump(&mut ctx), Some(Ended::Given { keys: HOLD_MAX, ms: 0 }));
    assert_eq!(told(&nonos_libc::take_sent()), vec![(3, 3)]);
}

#[test]
fn keys_given_to_the_focus_tell_nothing() {
    let mut ctx = two_windows();
    raise_unanswered();
    key_down(&mut ctx, I, 0);
    take_notice(&mut ctx, WM, &notice(B));
    assert_eq!(pump(&mut ctx), Some(Ended::Given { keys: 1, ms: 0 }));
    assert!(told(&nonos_libc::take_sent()).is_empty());
}

fn notice(pid: u32) -> [u8; NOTIFY_LEN] {
    let mut frame = [0u8; NOTIFY_LEN];
    encode_notify(&mut frame, NOTIFY_KIND_FOCUSED, pid, 0x5749_4E00 | pid, 0, 0);
    frame
}

/// The question for the key timed out with the notice already on its way:
/// taken in the next pass, the notice alone gives the key, and no further
/// question is needed. A notice taken before the key was held names a focus
/// older than the key, and releases nothing.
#[test]
fn the_notice_alone_releases_keys_whose_question_timed_out() {
    let mut ctx = two_windows();
    take_notice(&mut ctx, WM, &notice(A));
    raise_unanswered();
    key_down(&mut ctx, I, 0);
    assert_eq!(pump(&mut ctx), None, "the older notice releases nothing");
    take_notice(&mut ctx, WM, &notice(B));
    assert_eq!(pump(&mut ctx), Some(Ended::Given { keys: 1, ms: 0 }));
    let to: Vec<u32> = nonos_libc::take_sent()
        .iter()
        .filter(|(_, f)| u16::from_le_bytes([f[8], f[9]]) == INPUT_KIND_KEY_DOWN)
        .map(|(pid, _)| *pid)
        .collect();
    assert_eq!(to, vec![B]);
    let drain = RUNNER.find("drain_ipc(&mut ctx, &mut rx, &mut tx);").expect("notices taken");
    let pump = RUNNER.find("hold_on(&mut ctx);").expect("then the hold pumped");
    assert!(drain < pump, "each pass takes the notices before it pumps the hold");
}

#[test]
fn the_router_and_the_shell_name_the_notice_alike() {
    assert_eq!(
        crate::protocol::NOTICE_KEYS_GIVEN_UP,
        crate::shell_router_notice::NOTICE_KEYS_GIVEN_UP
    );
}

#[test]
fn the_shell_says_a_few_notices_a_boot_at_most() {
    let said: Vec<u32> = (0..=100_000).filter(|&n| keys_said_at(n)).collect();
    assert_eq!(said, [1, 8, 64]);
}

const C: u32 = 22;

/// A key press the window in front cannot take, its inbox full: the router
/// sends it nowhere else, counts it with the held keys given up and tells
/// the shell at once. Its release, dropped too, adds nothing.
#[test]
fn a_press_the_focus_refuses_is_told_to_the_shell() {
    let mut ctx = two_windows();
    nonos_libc::set_full(A, true);
    key_down(&mut ctx, I, 0);
    let frames = nonos_libc::take_sent();
    assert_eq!(told(&frames), vec![(1, 1)]);
    assert!(frames.iter().all(|(pid, _)| *pid == SHELL), "no key to anyone else");
    key_up(&mut ctx, I, 0);
    assert!(told(&nonos_libc::take_sent()).is_empty(), "a release is no key given up");
    nonos_libc::set_full(A, false);
    key_down(&mut ctx, I, 0);
    key_up(&mut ctx, I, 0);
    assert!(told(&nonos_libc::take_sent()).is_empty(), "a key taken tells nothing");
}

/// The window in front belongs to a process that takes no keys: the press
/// is given up and said, as one held too long would be.
#[test]
fn a_press_for_a_process_that_takes_no_keys_is_told_to_the_shell() {
    let mut ctx = two_windows();
    world::open(C, 0, 400, 100, 100);
    world::set_focus(C);
    key_down(&mut ctx, I, 0);
    assert_eq!(told(&nonos_libc::take_sent()), vec![(1, 1)]);
    key_up(&mut ctx, I, 0);
    assert!(told(&nonos_libc::take_sent()).is_empty());
    // Counted with the held keys: the next hold given up says the sum.
    raise_unanswered();
    key_down(&mut ctx, I, 0);
    let _ = expire(&mut ctx);
    assert_eq!(told(&nonos_libc::take_sent()), vec![(1, 2)]);
}
