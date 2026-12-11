// A test runs every short reply through the reader; any panic fails it.

//! Every reply up to six characters over the characters the reader keys on,
//! and every value up to five after the result and revert-data keys, read or
//! refused without a panic. This is what the Kani harness claimed and never
//! finished proving: CBMC searching symbolic text for each key ran out of
//! memory (NKA-2026-148).

use super::reply::one;

const ALPHABET: &[u8] = b"\"{}:,0xaf r";

/// Every string over ALPHABET of length 0 to `max`.
fn every(max: usize) -> impl Iterator<Item = Vec<u8>> {
    (0..=max).flat_map(|len| {
        let n = ALPHABET.len().pow(len as u32);
        (0..n).map(move |mut i| {
            (0..len)
                .map(|_| {
                    let c = ALPHABET[i % ALPHABET.len()];
                    i /= ALPHABET.len();
                    c
                })
                .collect()
        })
    })
}

fn read(bytes: &[u8]) {
    let Ok(text) = core::str::from_utf8(bytes) else { return };
    if let Ok(answer) = one(text) {
        let _ = answer.quantity();
        let _ = answer.word();
        let _ = answer.data();
    }
}

#[test]
fn every_short_reply_is_read_or_refused() {
    for tail in every(6) {
        read(&tail);
    }
}

#[test]
fn every_short_value_after_each_key_is_read_or_refused() {
    let shapes: [(&[u8], &[u8]); 3] = [
        (b"{\"result\":", b"}"),
        (b"{\"result\":\"0x", b"\"}"),
        (b"{\"error\":{\"data\":\"0x", b"\"}}"),
    ];
    for (prefix, suffix) in shapes {
        for tail in every(5) {
            read(&[prefix, &tail, suffix].concat());
        }
    }
}
