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
//! Real messages mangled the way an attacker would send them, a byte changed,
//! dropped or added, are refused or read whole: never a panic, never a read
//! past their end.

use super::*;

/// A fixed-seed generator, so a failure names the input that made it.
fn next(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

/// `seed` with one to three random edits: a byte changed, a byte dropped,
/// or a byte added; at most a few bytes off a real message, so most of the
/// cases reach the fields past the head.
fn mutate(seed: &[u8], s: &mut u64) -> Vec<u8> {
    let mut b = seed.to_vec();
    for _ in 0..1 + next(s) % 3 {
        let at = if b.is_empty() { 0 } else { (next(s) as usize) % b.len() };
        match next(s) % 3 {
            0 if !b.is_empty() => b[at] = next(s) as u8,
            1 if !b.is_empty() => {
                b.remove(at);
            }
            _ => b.insert(at, next(s) as u8),
        }
    }
    b
}

#[test]
fn mangled_messages_never_panic_and_never_read_past_their_end() {
    let lists = [list(3, &[CALC, TERM, VIEWER, GREX]), list(9, &[CALC]), list(1, &[])];
    let mut out = [0u8; LAUNCH_REPLY_MAX];
    let n = write_launch_reply(&mut out, Status::Opened, b"Calculator is opening").unwrap();
    let reply = out[..n].to_vec();
    let mut s = 0x9E37_79B9_7F4A_7C15u64;
    let (mut lists_read, mut replies_read, mut cases) = (0u32, 0u32, 0u32);
    for case in 0..30_000u32 {
        let b = mutate(&lists[case as usize % lists.len()], &mut s);
        if let Ok(r) = read_list_reply(&b, Some(3)) {
            let used: usize = r.entries().map(|e| 3 + e.label.len()).sum();
            assert!(r.unchanged() || 6 + used == b.len(), "case {case}: read short");
            assert!(r.entries().all(|e| !e.label.is_empty() && e.label.len() <= LABEL_MAX));
            lists_read += 1;
        }
        let b = mutate(&reply, &mut s);
        if let Ok((_, words)) = read_launch_reply(&b) {
            assert_eq!(2 + words.len(), b.len(), "case {case}: read short");
            replies_read += 1;
        }
        let _ = read_launch_request(&b);
        cases += 1;
    }
    // Enough survive the edits that the accepting paths run too.
    assert!(lists_read > cases / 50, "only {lists_read} of {cases} lists read");
    assert!(replies_read > cases / 50, "only {replies_read} of {cases} replies read");
}
