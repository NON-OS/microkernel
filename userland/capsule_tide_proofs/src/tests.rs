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
//! The capsule text: heap sizes, sleep and volume names, its stats and
//! workers lines, and the model catalogue it serves.
use super::text::{
    heap_sizes, sleep_name, stats_line, steps_down, volume_name, workers_line, HEAP_MAX, HEAP_MIN,
};
use tide_engine::catalogue::MODELS;

/// The names of the data volume: a slash and 1 to 63 of [A-Za-z0-9._-].
fn volume_accepts(n: &[u8]) -> bool {
    n.first() == Some(&b'/')
        && (2..=64).contains(&n.len())
        && n[1..].iter().all(|c| c.is_ascii_alphanumeric() || b"._-".contains(c))
}

#[test]
fn every_model_file_and_sleeping_cache_has_a_volume_name() {
    for e in MODELS {
        assert!(volume_accepts(&volume_name(e.file)), "{}", e.file);
    }
    for key in [0u64, 1, 0xdead_beef, u64::MAX] {
        let n = sleep_name(key);
        assert!(volume_accepts(&n));
        let hex = std::str::from_utf8(&n[12..]).unwrap();
        assert_eq!(u64::from_str_radix(hex, 16).unwrap(), key);
    }
    assert_ne!(sleep_name(1), sleep_name(16), "each session its own file");
}

#[test]
fn the_stats_line_reads_back() {
    let body = [0x00u8, 0x7f, 0xff, 0x10];
    let l = stats_line(0x0401, 4, &body);
    assert_eq!(l, b"[TIDE] nevl 0401 0004 007fff10\n");
    let text = std::str::from_utf8(&l).unwrap().trim_end();
    let words: Vec<&str> = text.split(' ').collect();
    assert_eq!(words[..2], ["[TIDE]", "nevl"]);
    assert_eq!(u16::from_str_radix(words[2], 16).unwrap(), 0x0401);
    let back: Vec<u8> = (0..words[4].len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&words[4][i..i + 2], 16).unwrap())
        .collect();
    assert_eq!(back, body);
    assert_eq!(stats_line(1, 2, &[]), b"[TIDE] nevl 0001 0002 \n");
}

#[test]
fn a_refused_class_heap_steps_down_in_eighths_to_half() {
    // The 16g class 11221 MiB heap the kernel would not map.
    let heap = 11221u64 << 20;
    let steps = steps_down(heap);
    assert_eq!(steps.map(|b| b >> 20), [9818, 8415, 7013, 5610]);
    assert!(steps.windows(2).all(|w| w[0] > w[1]) && steps[0] < heap);
    assert!(steps.iter().all(|b| b % (1 << 20) == 0), "whole MiB");
}

#[test]
fn heaps_follow_what_is_free() {
    assert_eq!(heap_sizes(0), [HEAP_MIN; 3]);
    assert_eq!(heap_sizes(1 << 30), [256 << 20, 128 << 20, HEAP_MIN]);
    assert_eq!(heap_sizes(64 << 30), [HEAP_MAX, HEAP_MAX / 2, HEAP_MIN]);
    for free in [100 << 20, 3 << 30, 7 << 30] {
        let s = heap_sizes(free);
        assert!(s[0] >= s[1] && s[1] >= s[2] && s[2] == HEAP_MIN);
    }
}

#[test]
fn the_workers_line() {
    assert_eq!(workers_line(0), b"[TIDE] workers 0\n");
    assert_eq!(workers_line(15), b"[TIDE] workers 15\n");
}
