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
//! The memory of a held model: a heap with no room for it refuses the
//! open, the gate of a development image keeps none of it once the engine
//! serves, and the weights of the class lie in a room of their own, so a
//! block another part of the engine keeps past one model never splits the
//! room the next model needs.

use crate::sizing::{held_bytes, model_bytes};
use crate::weights::{room_for, room_in, Room, Runs, PAGE};
use alloc::alloc::{alloc, Layout};
use tide_abi::errno;
use tide_engine::tiers::CLASSES;

const SERVER: &str = include_str!("../../capsule_tide/src/server.rs");
const RUNNER: &str = include_str!("../../capsule_tide/src/host/runner.rs");
const HEAP_BACK: &str = include_str!("../../capsule_tide/src/heap_back.rs");
const MEMORY: &str = include_str!("../../capsule_tide/src/memory.rs");

#[test]
fn a_model_that_fits_is_given_its_bytes() {
    assert_eq!(room_for(4096).as_deref(), Ok(&[0u8; 4096][..]));
    assert_eq!(room_for(0).as_deref(), Ok(&[][..]));
}

#[test]
fn a_model_the_heap_has_no_room_for_is_refused() {
    assert_eq!(room_for(1 << 62).err(), Some(errno::ENOMEM), "no such block");
    assert_eq!(room_for(u64::MAX).err(), Some(errno::ENOMEM), "past the address space");
    assert!(RUNNER.contains("super::weights::room_for(span)?"), "the runner asks for it");
}

#[test]
fn the_gate_keeps_no_model_once_the_engine_serves() {
    let gate = SERVER.find("crate::gate::run(&mut TideHost::new(").expect("a host of its own");
    let host = SERVER.find("let mut host = TideHost::new(").expect("the host that serves");
    assert!(gate < host, "the gate is over, its models given back, before the engine serves");
}

/// A room of `len` bytes, page aligned, for the run of the test.
fn room(len: usize) -> &'static Room {
    let layout = Layout::from_size_align(len, PAGE).unwrap();
    // SAFETY: not zero sized; checked for null below.
    let base = unsafe { alloc(layout) };
    assert!(!base.is_null());
    let room: &'static Room = Box::leak(Box::new(Room::new()));
    // SAFETY: a fresh block of `len` bytes, page aligned, leaked, so it lives
    // for the run, and nothing else holds it.
    assert!(unsafe { room.hand(base, len) });
    room
}

/// The boot that refused coder-1.5b: a model held, a small block kept past
/// it, the model dropped, and another of nearly the whole class opened.
/// In one first-fit heap (the runs stand for it) the small block lands
/// after the first model and the second no longer fits in one piece; with
/// the weights in their room the small block lands in the heap, and the
/// second model is given the room.
#[test]
fn a_model_opened_after_another_is_given_the_room_whatever_was_kept() {
    const CLASS: usize = 256 * PAGE;
    const FIRST: usize = 200 * PAGE + 123;
    const SECOND: usize = CLASS - 2 * PAGE;

    let mut shared = Runs::of(CLASS + 16 * PAGE);
    let first = shared.take(FIRST).expect("the first model");
    let _kept = shared.take(64).expect("a small block while it is held");
    shared.give(first, FIRST);
    assert_eq!(shared.take(SECOND), None, "one heap: the kept block splits it");

    let room = room(CLASS);
    let first = room_in(room, FIRST as u64).expect("the first model");
    assert!(first.in_room(), "its weights lie in the room");
    assert_eq!(first.len(), FIRST);
    let kept = vec![7u8; 64];
    drop(first);
    let second = room_in(room, SECOND as u64).expect("the second model");
    assert!(second.in_room(), "given the room, not a piece of the heap");
    assert!(second.iter().all(|&b| b == 0), "the bytes of the first are cleared");
    assert_eq!(kept, [7u8; 64]);
    drop(second);
    assert_eq!(room.largest(), CLASS, "the room whole again");
}

/// A draft held beside a coder keeps its run; the coder given back and a
/// new one opened, the room still has it, and the runs join as each goes.
#[test]
fn the_runs_of_the_room_join_as_models_go() {
    let room = room(64 * PAGE);
    let draft = room_in(room, (8 * PAGE) as u64).unwrap();
    let coder = room_in(room, (50 * PAGE) as u64).unwrap();
    assert!(draft.in_room() && coder.in_room());
    assert_eq!(room.largest(), 6 * PAGE);
    drop(coder);
    assert_eq!(room.largest(), 56 * PAGE, "the run of the coder joins the free end");
    let again = room_in(room, (56 * PAGE) as u64).unwrap();
    assert!(again.in_room());
    drop(draft);
    drop(again);
    assert_eq!(room.largest(), 64 * PAGE);
    let past = room_in(room, (65 * PAGE) as u64).unwrap();
    assert!(!past.in_room(), "a model the room has no run for takes the heap");
}

#[test]
fn runs_given_back_in_any_order_join_whole() {
    let mut r = Runs::of(10 * PAGE);
    let a = r.take(PAGE).unwrap();
    let b = r.take(3 * PAGE).unwrap();
    let c = r.take(PAGE).unwrap();
    assert_eq!((a, b, c), (0, PAGE, 4 * PAGE));
    r.give(a, PAGE);
    r.give(c, PAGE);
    assert_eq!(r.largest(), 6 * PAGE, "c joins the free end, a stays apart");
    r.give(b, 3 * PAGE);
    assert_eq!(r, Runs::of(10 * PAGE), "one run again");
}

#[test]
fn a_room_is_handed_once() {
    let room = room(4 * PAGE);
    // SAFETY: refused before anything is read or written.
    assert!(!unsafe { room.hand(core::ptr::NonNull::dangling().as_ptr(), PAGE) });
    assert_eq!(room.bytes(), 4 * PAGE);
}

/// The room is the held models of the class as a host lays them, inside
/// the bytes of models the heap of the class already counts.
#[test]
fn the_room_of_each_class_is_its_held_models_inside_its_heap() {
    for class in CLASSES.iter() {
        let held = held_bytes(class).unwrap();
        let models = model_bytes(class).unwrap();
        assert!(held <= models, "class {}: room inside the models of the heap", class.name);
        assert_eq!(held % PAGE as u64, 0);
    }
    let small = CLASSES.iter().find(|c| c.name == "4g").expect("4g");
    assert!(held_bytes(small).unwrap() >= 1_117_320_768, "coder-1.5b whole");
    assert!(held_bytes(small).unwrap() < 1_117_320_768 + PAGE as u64);
}

#[test]
fn the_room_is_taken_before_the_heap_is_backed() {
    let room = HEAP_BACK.find("let room = room(").expect("the room");
    let block = HEAP_BACK.find("let p = unsafe { alloc(layout) };").expect("the block");
    assert!(room < block, "the room first, while the heap is empty");
    assert!(HEAP_BACK.contains("crate::host::ROOM.hand(p, weights)"));
    assert!(MEMORY.contains("held_bytes(c)"));
}
