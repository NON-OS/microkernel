// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A waveform peak closes after exactly its stretch of samples, the held
//! peaks merge before they reach their cap, and a waveform with fewer peaks
//! than bars still draws every bar, each the loudest peak under it.

use crate::peaks::{Peaks, MAX_PEAKS};

/* FIRST_STRETCH in peaks.rs: samples per peak before any merge. */
const STRETCH: usize = 64;

#[test]
fn a_peak_closes_after_exactly_its_stretch() {
    let mut p = Peaks::default();
    p.push(&[0; STRETCH]);
    p.push(&[9000; STRETCH]);
    assert_eq!(p.finish(2), [0, 255], "the loud stretch does not leak into the quiet one");
}

#[test]
fn held_peaks_merge_before_their_cap() {
    let mut p = Peaks::default();
    for _ in 0..3 * MAX_PEAKS {
        p.push(&[1000; STRETCH]);
        assert!(p.held() < MAX_PEAKS, "held {}", p.held());
    }
}

#[test]
fn fewer_peaks_than_bars_still_draw_every_bar() {
    let mut p = Peaks::default();
    p.push(&[9000; 2 * STRETCH]);
    assert_eq!(p.finish(8), [255; 8]);
}

#[test]
fn a_bar_is_the_loudest_of_every_peak_under_it() {
    let mut p = Peaks::default();
    for _ in 0..2 {
        p.push(&[0; STRETCH]);
        p.push(&[9000; STRETCH]);
    }
    assert_eq!(p.finish(2), [255, 255], "each bar spans a quiet then a loud peak");
}
