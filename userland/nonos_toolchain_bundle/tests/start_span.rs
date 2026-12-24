// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The span a start stages: the image and the hashes each rounded to a
//! page, then one chunk and one bounce, and no answer past u64.

use nonos_toolchain_bundle::{start_span, Name, Record, CHUNK, START_BOUNCE, START_IMAGE_MAX};

fn record(body_len: u64) -> Record {
    Record { name: Name::parse("llvm").expect("name"), root: [0; 32], body_len, table_len: 0 }
}

#[test]
fn a_small_start_adds_a_page_of_hashes_a_chunk_and_a_bounce() {
    // Three chunks: 96 bytes of hashes, one page once rounded.
    let r = record(3 * CHUNK - 1);
    assert_eq!(start_span(1, &r), Some(4096 + 4096 + CHUNK + START_BOUNCE));
    assert_eq!(start_span(4096, &r), Some(4096 + 4096 + CHUNK + START_BOUNCE));
    assert_eq!(start_span(4097, &r), Some(8192 + 4096 + CHUNK + START_BOUNCE));
}

#[test]
fn the_hashes_of_a_large_bundle_count() {
    // 262 144 chunks, the most a bundle has: 8 MiB of hashes.
    let r = record(262_144 * CHUNK);
    let hashes = 262_144 * 32;
    assert_eq!(start_span(8192, &r), Some(8192 + hashes + CHUNK + START_BOUNCE));
}

#[test]
fn an_image_at_the_class_passes_it_once_the_scratch_is_added() {
    let r = record(CHUNK);
    let span = start_span(START_IMAGE_MAX, &r).expect("span");
    assert!(span > START_IMAGE_MAX);
    let room = START_IMAGE_MAX - (4096 + CHUNK + START_BOUNCE);
    assert_eq!(start_span(room, &r), Some(START_IMAGE_MAX));
}

#[test]
fn no_span_past_u64() {
    assert_eq!(start_span(u64::MAX, &record(CHUNK)), None);
    assert_eq!(start_span(u64::MAX - 4095, &record(CHUNK)), None);
}

#[test]
fn the_bounce_is_the_step_of_the_kernel_read() {
    let fetch = include_str!("../../../src/fs/toolchains/fetch.rs");
    assert!(fetch.contains("const _: () = assert!(BOUNCE as u64 == START_BOUNCE);"));
}
