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

//! The kept release roots in the keyring (`capsule_keyring/src/roots`):
//! the hand-over reaches the kernel once a boot as handed, the newest bytes
//! are read once a turn and offered to the shell only when newer, the
//! give-up comes once and shuts the hand-over, and only the shell asks.

use core::cell::Cell;

use nonos_lock::roots_wire::{Handed, E_IO, OP_ROOTS_LOAD, OP_ROOTS_STATE};
use nonos_lock::wire::{E_ACCES, E_EXIST, E_INVAL, OK, OP_LOCK_STATE};

use crate::server::protocol::roots_callers::roots_may_ask;
use crate::server::roots_kept::{Kept, GAVE_UP, HANDOVER_MS};

fn handed_over(k: &mut Kept, handed: Handed<'_>) -> (i32, u32, Option<Vec<u8>>) {
    let seen = core::cell::RefCell::new(None);
    let (status, n) = k.load(handed, |b| {
        *seen.borrow_mut() = Some(b.map(<[u8]>::to_vec).unwrap_or_default());
        Ok(2)
    });
    (status, n, seen.into_inner())
}

#[test]
fn an_absent_file_reaches_the_kernel_as_no_list() {
    let mut k = Kept::new(0);
    let asked = Cell::new(None);
    let (status, _) = k.load(Handed::NoFile, |b| {
        asked.set(Some(b.is_none()));
        Ok(0)
    });
    assert_eq!((status, asked.get()), (OK, Some(true)), "no file sent as bytes");
}

#[test]
fn a_file_reaches_the_kernel_byte_for_byte_and_once() {
    let mut k = Kept::new(0);
    let file = [0x3Cu8; 1029];
    assert_eq!(handed_over(&mut k, Handed::File(&file)), (OK, 2, Some(file.to_vec())));
    let (status, _, again) = handed_over(&mut k, Handed::File(&file));
    assert_eq!((status, again), (E_EXIST, None), "the kernel asked a second time");
    let mut refused = Kept::new(0);
    assert_eq!(refused.load(Handed::File(&[1]), |_| Err(-13)), (E_ACCES, 0));
    // A seal key the kernel could not derive reaches the shell as its own.
    assert_eq!(Kept::new(0).load(Handed::File(&[1]), |_| Err(-5)), (E_IO, 0));
    assert_eq!(Kept::new(0).load(Handed::File(&[1]), |_| Err(-22)), (E_INVAL, 0));
}

#[test]
fn newer_bytes_are_offered_once_and_none_when_unchanged() {
    let mut k = Kept::new(0);
    let _ = handed_over(&mut k, Handed::NoFile);
    assert_eq!(k.state(0), (0, &[][..]), "bytes offered before any seal");
    let held = Cell::new(u64::MAX);
    k.tick(5, |g| {
        held.set(g);
        Some((vec![7; 4], 3))
    });
    assert_eq!(held.get(), 0, "the kernel asked for other than the held generation");
    assert_eq!(k.state(0), (3, &[7u8; 4][..]), "a write after a new generation");
    assert_eq!(k.state(3), (3, &[][..]), "a write when unchanged");
    k.tick(6, |g| {
        held.set(g);
        None
    });
    assert_eq!((held.get(), k.state(3)), (3, (3, &[][..])), "one ask a turn, with the held one");
}

#[test]
fn with_no_hand_over_in_time_the_give_up_is_written_once_and_shuts_the_boot() {
    let mut k = Kept::new(1_000);
    let read = |_| -> Option<(Vec<u8>, u64)> { panic!("the kernel was read before a hand-over") };
    assert_eq!(k.tick(1_000 + HANDOVER_MS - 1, read), None);
    assert_eq!(k.tick(1_000 + HANDOVER_MS, read), Some(GAVE_UP));
    assert_eq!(k.tick(1_000 + 2 * HANDOVER_MS, read), None, "the give-up written twice");
    let line = String::from_utf8_lossy(GAVE_UP);
    assert!(line.contains("enrolment of release apps stays shut this boot"));
    let (status, _, asked) = handed_over(&mut k, Handed::NoFile);
    assert_eq!((status, asked), (E_EXIST, None), "op 14 asked after the give-up");
}

#[test]
fn only_the_shell_hands_over_and_reads() {
    let owner = |n: &[u8]| (n == b"desktop_shell").then_some(31);
    for op in [OP_ROOTS_LOAD, OP_ROOTS_STATE] {
        assert!(roots_may_ask(op, 31, owner));
        assert!(!roots_may_ask(op, 32, owner) && !roots_may_ask(op, 0, |_| Some(0)));
    }
    assert!(!roots_may_ask(OP_LOCK_STATE, 31, owner), "a lock op let through");
}
