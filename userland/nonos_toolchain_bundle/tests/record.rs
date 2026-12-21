// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The record and its two checks: the chunk hashes against the root, then
//! each chunk of the body, header and table included, against its hash.

use nonos_toolchain_bundle::{write, BundleError, Item, Kind, Mode, Record, CHUNK, MAX_CHUNKS};

fn item<'a>(path: &'a str, kind: Kind, mode: Mode, bytes: &'a [u8]) -> Item<'a> {
    Item { path, kind, mode, bytes, root: [0; 32] }
}

/// A body of three chunks, the last short.
fn sample() -> (Vec<u8>, Record) {
    static BIG: [u8; 150_000] = [5; 150_000];
    let items = [
        item("lib", Kind::Directory, Mode::Directory, &[]),
        item("lib/big", Kind::File, Mode::Data, &BIG),
    ];
    write("tc", &items).expect("write")
}

fn hashes<'a>(file: &'a [u8], record: &Record) -> &'a [u8] {
    &file[usize::try_from(record.hashes_at().expect("at")).expect("usize")..]
}

#[test]
fn record_of_a_written_bundle_is_the_one_written() {
    let (file, record) = sample();
    assert_eq!(Record::of(&file), Ok(record));
    assert_eq!(record.chunk_count(), record.body_len.div_ceil(CHUNK));
    assert_eq!(record.chunk_count(), 3);
    assert_eq!(record.check_hashes(hashes(&file, &record)), Ok(()));
}

#[test]
fn changed_byte_of_the_body_fails_its_chunk() {
    let (file, record) = sample();
    let last = usize::try_from(record.body_len).expect("usize") - 1;
    for (at, chunk) in [(5, 0), (130, 0), (70_000, 1), (last, 2)] {
        let mut bad = file.clone();
        bad[at] ^= 1;
        let span = record.chunk_span(chunk).expect("span");
        let range =
            usize::try_from(span.start).expect("start")..usize::try_from(span.end).expect("end");
        let bytes = &bad[range];
        assert_eq!(
            record.check_chunk(hashes(&file, &record), chunk, bytes),
            Err(BundleError::Chunk(chunk))
        );
    }
}

#[test]
fn changed_hash_changes_the_root() {
    let (file, record) = sample();
    let mut bad = file.clone();
    *bad.last_mut().expect("byte") ^= 1;
    assert_eq!(record.check_hashes(hashes(&bad, &record)), Err(BundleError::Root));
    let h = hashes(&file, &record);
    assert_eq!(record.check_hashes(&h[..h.len() - 32]), Err(BundleError::Root));
    let other = Record { body_len: record.body_len + 1, ..record };
    assert_eq!(other.check_hashes(h), Err(BundleError::Root), "sizes are in the root");
}

#[test]
fn chunk_of_the_wrong_size_or_index_fails() {
    let (file, record) = sample();
    let (h, chunk) = (hashes(&file, &record), usize::try_from(CHUNK).expect("usize"));
    assert_eq!(record.check_chunk(h, 0, &file[..chunk]), Ok(()));
    assert_eq!(record.check_chunk(h, 0, &file[..chunk - 1]), Err(BundleError::Chunk(0)));
    assert_eq!(record.check_chunk(h, 3, &[]), Err(BundleError::Chunk(3)));
    assert_eq!(record.chunk_span(3), None);
}

#[test]
fn chunks_touched_by_a_read() {
    let (_, record) = sample();
    assert_eq!(record.chunks_touched(0, 0), Some(0..0));
    assert_eq!(record.chunks_touched(CHUNK - 1, 2), Some(0..2));
    assert_eq!(record.chunks_touched(CHUNK, CHUNK), Some(1..2));
    assert_eq!(record.chunks_touched(0, record.body_len), Some(0..3));
    assert_eq!(record.chunks_touched(1, record.body_len), None);
    assert_eq!(record.chunks_touched(u64::MAX, 2), None);
}

#[test]
fn file_with_bytes_after_its_hashes_is_refused() {
    let (mut file, record) = sample();
    file.push(0);
    assert_eq!(Record::of(&file), Err(BundleError::Chunks(record.chunk_count())));
    file.truncate(file.len() - 2);
    assert_eq!(Record::of(&file), Err(BundleError::Chunks(record.chunk_count())));
}

#[test]
fn body_past_the_chunk_bound_is_refused() {
    let (mut file, _) = sample();
    let huge = MAX_CHUNKS * CHUNK + 1;
    file[24..32].copy_from_slice(&huge.to_le_bytes());
    let parsed = nonos_toolchain_bundle::Index::parse(&file, huge).map(|_| ());
    assert_eq!(parsed, Err(BundleError::Chunks(MAX_CHUNKS + 1)));
}

#[test]
fn record_of_a_bundle_with_a_changed_payload_is_refused() {
    let (mut file, _) = sample();
    file[70_000] ^= 1;
    assert_eq!(Record::of(&file), Err(BundleError::Chunk(1)));
}

#[test]
fn no_chunk_starts_at_the_end_of_a_body_of_whole_chunks() {
    static FILL: [u8; 2 * 65_536 - 4096] = [3; 2 * 65_536 - 4096];
    let (_, record) = write("tc", &[item("f", Kind::File, Mode::Data, &FILL)]).expect("write");
    assert_eq!(record.body_len, 2 * CHUNK);
    assert_eq!(record.chunk_span(1), Some(CHUNK..2 * CHUNK));
    assert_eq!(record.chunk_span(2), None);
}
