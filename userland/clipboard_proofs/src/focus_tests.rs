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

//! Who may use the clipboard. It answers any capsule holding IPC, so the
//! ops that read or change the entry are served only to the app holding
//! keyboard focus, or the desktop shell; a capsule in the background gets
//! E_ACCES and the entry stays as it was. The generation and a clear of
//! one's own copy are what the Linux bridge needs in the background, and
//! neither tells anything of the content.

use crate::protocol::{
    E_ACCES, E_STALE, HDR_LEN, MAGIC, OP_CLEAR, OP_CLEAR_IF, OP_COPY, OP_GENERATION,
    OP_HEALTHCHECK, OP_PASTE, STATUS_LEN, VERSION,
};
use crate::route_tests::{answer_from, APP};
use crate::server::handlers::at_hand;
use crate::state::Clipboard;

const BACKGROUND: u32 = 9;
const SHELL: u32 = 3;

fn frame(op: u16, body: &[u8]) -> Vec<u8> {
    let mut f = Vec::new();
    f.extend_from_slice(&MAGIC.to_le_bytes());
    f.extend_from_slice(&VERSION.to_le_bytes());
    f.extend_from_slice(&op.to_le_bytes());
    f.extend_from_slice(&[0, 0, 0, 0]);
    f.extend_from_slice(&1u32.to_le_bytes());
    f.extend_from_slice(&(body.len() as u32).to_le_bytes());
    f.extend_from_slice(body);
    f
}

fn status(reply: &[u8]) -> i32 {
    i32::from_le_bytes(reply[HDR_LEN..HDR_LEN + 4].try_into().unwrap())
}

fn copy(clip: &mut Clipboard, group: u32, hand: bool, text: &[u8]) -> i32 {
    let mut body = 1u32.to_le_bytes().to_vec();
    body.extend_from_slice(text);
    status(&answer_from(clip, &frame(OP_COPY, &body), group, hand).0)
}

fn paste(clip: &mut Clipboard, group: u32, hand: bool) -> (i32, Vec<u8>) {
    let r = answer_from(clip, &frame(OP_PASTE, &1u32.to_le_bytes()), group, hand).0;
    let body = r.get(HDR_LEN + STATUS_LEN + 4..).unwrap_or(&[]).to_vec();
    (status(&r), body)
}

fn generation(clip: &mut Clipboard, group: u32) -> (u64, bool) {
    let (r, asked) = answer_from(clip, &frame(OP_GENERATION, &[]), group, false);
    assert!(!asked, "the generation never asks the window manager");
    assert_eq!(status(&r), 0);
    let at = HDR_LEN + STATUS_LEN;
    let gen = u64::from_le_bytes(r[at..at + 8].try_into().unwrap());
    let mine = u32::from_le_bytes(r[at + 8..at + 12].try_into().unwrap());
    assert!(mine <= 1);
    (gen, mine == 1)
}

fn fresh() -> Clipboard {
    Clipboard::new(16, 256 * 1024, 0, 0)
}

#[test]
fn a_capsule_in_the_background_cannot_read_swap_or_clear() {
    let mut clip = fresh();
    assert_eq!(copy(&mut clip, APP, true, b"correct horse"), 0);
    let before = generation(&mut clip, APP).0;
    assert_eq!(paste(&mut clip, BACKGROUND, false), (E_ACCES, vec![]), "no content in the refusal");
    assert_eq!(copy(&mut clip, BACKGROUND, false, b"0xattacker"), E_ACCES);
    let (r, _) = answer_from(&mut clip, &frame(OP_CLEAR, &[]), BACKGROUND, false);
    assert_eq!(status(&r), E_ACCES);
    assert_eq!(generation(&mut clip, APP).0, before, "nothing changed");
    assert_eq!(paste(&mut clip, APP, true), (0, b"correct horse".to_vec()));
}

#[test]
fn only_the_ops_that_need_it_ask_the_window_manager() {
    let mut clip = fresh();
    for (op, body, want) in [
        (OP_HEALTHCHECK, &[][..], false),
        (OP_GENERATION, &[][..], false),
        (OP_CLEAR_IF, &[0u8; 8][..], false),
        (OP_COPY, &[1, 0, 0, 0, b'x'][..], true),
        (OP_PASTE, &[1, 0, 0, 0][..], true),
        (OP_CLEAR, &[][..], true),
    ] {
        assert_eq!(answer_from(&mut clip, &frame(op, body), BACKGROUND, false).1, want, "op {op:#x}");
    }
}

#[test]
fn a_clear_if_clears_only_ones_own_copy_while_it_is_current() {
    let mut clip = fresh();
    assert_eq!(copy(&mut clip, APP, true, b"from the guest"), 0);
    let (gen, mine) = generation(&mut clip, APP);
    assert!(mine);
    assert_eq!(generation(&mut clip, BACKGROUND), (gen, false));
    let clear_if = |clip: &mut Clipboard, group: u32, g: u64| {
        status(&answer_from(clip, &frame(OP_CLEAR_IF, &g.to_le_bytes()), group, false).0)
    };
    assert_eq!(clear_if(&mut clip, BACKGROUND, gen), E_ACCES, "not its copy");
    assert_eq!(clear_if(&mut clip, APP, gen.wrapping_sub(1)), E_STALE);
    assert_eq!(paste(&mut clip, APP, true).1, b"from the guest");
    // The shell copied since: the app's clear no longer reaches it.
    assert_eq!(copy(&mut clip, SHELL, true, b"newer"), 0);
    assert_eq!(clear_if(&mut clip, APP, gen), E_ACCES);
    let (now, _) = generation(&mut clip, SHELL);
    assert_eq!(clear_if(&mut clip, SHELL, now), 0);
    assert_eq!(paste(&mut clip, APP, true), (0, vec![]));
    assert_eq!(generation(&mut clip, SHELL), (now + 1, false), "a clear moves the generation");
}

#[test]
fn every_change_moves_the_generation() {
    let mut clip = fresh();
    let mut last = generation(&mut clip, APP).0;
    for text in [&b"a"[..], b"b", b"b"] {
        assert_eq!(copy(&mut clip, APP, true, text), 0);
        let now = generation(&mut clip, APP).0;
        assert!(now != last, "a copy of the same bytes still counts");
        last = now;
    }
    assert!(!clip.expire_if_idle(0), "no idle clear when it is off");
    let mut idle = Clipboard::new(16, 1024, 10, 0);
    assert_eq!(copy(&mut idle, APP, true, b"x"), 0);
    let g = generation(&mut idle, APP).0;
    assert!(idle.expire_if_idle(2_000_000));
    assert_eq!(generation(&mut idle, APP), (g + 1, false), "an expiry clears the copier too");
}

#[test]
fn at_hand_is_the_focused_process_or_the_shell() {
    assert!(at_hand(APP, Some(APP), Some(SHELL)));
    assert!(at_hand(SHELL, Some(APP), Some(SHELL)));
    assert!(at_hand(SHELL, None, Some(SHELL)));
    assert!(!at_hand(BACKGROUND, Some(APP), Some(SHELL)));
    assert!(!at_hand(BACKGROUND, None, None));
    assert!(!at_hand(0, Some(0), Some(0)), "process 0 is nobody's");
    assert!(!at_hand(APP, None, None), "no answer from the window manager refuses");
}
