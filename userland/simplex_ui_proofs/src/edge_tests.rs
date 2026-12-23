// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Bounds held to the value: a probe that never hears back is stopped on
//! at WAIT_MS, objects count toward the nesting limit as arrays do, and a
//! frame of 65535 bytes still takes the two-byte length.

use crate::link::ws_frame::text;
use crate::model::start::{Phase, Start, DID_NOT_START, EBUSY, EVERY_MS, WAIT_MS};
use crate::proto::json::parse;

#[test]
fn a_probe_is_stopped_on_at_wait_ms() {
    let mut s = Start::new();
    let mut first = true;
    let mut at = None;
    for now in (0..4 * WAIT_MS).step_by(EVERY_MS as usize) {
        if s.tick(now).launch.is_some() {
            s.launched(if first { 0 } else { EBUSY }, now);
            first = false;
        }
        if s.phase == Phase::Stopped(DID_NOT_START) {
            at = Some(now);
            break;
        }
    }
    assert_eq!(at, Some((WAIT_MS + EVERY_MS - 1) / EVERY_MS * EVERY_MS));
}

#[test]
fn objects_count_toward_the_nesting_limit() {
    let nest = |n: usize| "{\"a\":".repeat(n) + "1" + &"}".repeat(n);
    assert!(parse(&nest(100)).is_none());
    assert!(parse(&nest(20)).is_some());
}

#[test]
fn a_frame_of_65535_bytes_takes_the_two_byte_length() {
    let f = text(&"x".repeat(0xffff), [0; 4]);
    assert_eq!(&f[..4], [0x81, 0x80 | 126, 0xff, 0xff]);
    assert_eq!(f.len(), 4 + 4 + 0xffff);
}
