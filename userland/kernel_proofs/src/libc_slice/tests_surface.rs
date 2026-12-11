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
//! the slice forms of libc (libc/src/slice),
//! Surfaces, input, services and fresh memory: references and slices go
//! with their own sizes, filled values come back by value, and a fresh
//! mapping never names an address.

use super::slice::service::*;
use super::slice::surface::*;
use super::surface_registry::{InputEvent, SurfaceDescriptor};
use super::syscall::*;

#[test]
fn a_descriptor_comes_back_as_the_kernel_wrote_it() {
    let mut raw = vec![0u8; 48];
    raw[..4].copy_from_slice(&800u32.to_le_bytes());
    raw[24..32].copy_from_slice(&0x4000_0000u64.to_le_bytes());
    writes(vec![(1, raw)]);
    let d = surface_attach(5).expect("attached");
    assert_eq!((d.width, d.base_va), (800, 0x4000_0000));
    assert_eq!(last().1[0], 5);
    writes(vec![]);
    assert_eq!(core::mem::size_of::<SurfaceDescriptor>(), 48);
    assert_eq!(core::mem::size_of::<InputEvent>(), 32);
}

#[test]
fn references_and_slices_go_whole() {
    let d = SurfaceDescriptor::default();
    surface_register(&d);
    assert_eq!(last(), (N_MK_SURFACE_REGISTER, [&d as *const _ as u64, 0, 0, 0, 0, 0]));
    let ev = InputEvent::default();
    input_event_post(&ev);
    assert_eq!(last().1[0], &ev as *const _ as u64);
    let mut evs = [InputEvent::default(); 6];
    input_event_drain(&mut evs);
    assert_eq!(last(), (N_MK_INPUT_EVENT_DRAIN, [evs.as_ptr() as u64, 6, 0, 0, 0, 0]));
    service_register(b"net", 9);
    assert_eq!(last().1[1..3], [3, 9]);
}

#[test]
fn waits_and_lookups_return_what_the_kernel_wrote() {
    writes(vec![(2, 41u64.to_le_bytes().to_vec())]);
    assert_eq!(input_event_wait(40, 100), (0, 41));
    writes(vec![(2, 7u32.to_le_bytes().to_vec()), (3, 1234u32.to_le_bytes().to_vec())]);
    assert_eq!(service_lookup(b"net"), Ok((7, 1234)));
    answer(-2);
    assert_eq!(service_lookup(b"none"), Err(-2));
    answer(0);
    writes(vec![]);
}

#[test]
fn fresh_memory_names_no_address() {
    answer(0x7000_0000);
    assert_eq!(mmap_fresh(8192, 3), Ok(0x7000_0000 as *mut u8));
    assert_eq!(last(), (N_MK_MMAP, [0, 8192, 3, 0, 0, 0]));
    answer(-12);
    assert_eq!(mmap_fresh(1, 3), Err(-12));
    answer(0);
}
