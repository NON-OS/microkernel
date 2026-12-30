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
//! The read of the image of a sleeping session: refused before a byte is read
//! when the heap has no room for it, so the image stays on the volume and
//! the session sleeps on; read whole otherwise.

use crate::vault_read::{whole, READ};
use tide_bench::refusing;
use tide_engine::tide::IoError;

#[test]
fn an_image_the_heap_has_no_room_for_is_refused_before_a_read() {
    let mut reads = 0;
    let got = refusing(4095, || {
        whole(4096, |_, _| {
            reads += 1;
            1
        })
    });
    assert_eq!(got, Err(IoError::Memory));
    assert_eq!(reads, 0, "nothing read, so nothing taken");
}

#[test]
fn an_image_is_read_whole_in_reads_of_at_most_the_read_size() {
    let len = READ + 5;
    let mut calls = Vec::new();
    let got = whole(len, |at, into| {
        calls.push((at, into.len()));
        into.iter_mut().enumerate().for_each(|(i, b)| *b = ((at as usize + i) % 251) as u8);
        into.len() as i64
    })
    .unwrap();
    assert_eq!(calls, [(0, READ), (READ as u64, 5)]);
    assert!(got.iter().enumerate().all(|(i, b)| *b == (i % 251) as u8));
}

#[test]
fn a_failed_read_is_a_device_fault() {
    assert_eq!(whole(16, |_, _| -5), Err(IoError::Device));
    assert_eq!(whole(16, |_, _| 0), Err(IoError::Device));
}
