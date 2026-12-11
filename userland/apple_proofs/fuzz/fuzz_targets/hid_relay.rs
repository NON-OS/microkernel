// NONOS Operating System (AGPL-3.0-or-later)
//! The HID relay under any pushes and pops: it never panics, never holds
//! more than its capacity, gives every kept record back whole and in order
//! as the parser of the reader reads it, and refuses exactly what it counts.

#![no_main]

use std::collections::VecDeque;

use apple_proofs::apple::hid_relay::*;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let mut r = Relay::default();
    let mut model: VecDeque<(u8, u8, u32, Vec<u8>)> = VecDeque::new();
    let (mut held, mut seq, mut refused) = (0usize, 0u32, 0u64);
    let mut out = vec![0u8; HDR + BYTES_MAX];
    for op in data.chunks(4) {
        let [k, iface, a, b] =
            [op[0], *op.get(1).unwrap_or(&0), *op.get(2).unwrap_or(&0), *op.get(3).unwrap_or(&0)];
        if k & 1 == 0 {
            let len = usize::from(u16::from_le_bytes([a, b])) * 3 % (BYTES_MAX + 64);
            let bytes = vec![iface; len];
            let kind = k >> 1 & 3;
            let fits = len <= BYTES_MAX && held + HDR + len <= CAPACITY && (kind == 1 || kind == 2);
            assert_eq!(r.push(kind, iface, &bytes), fits);
            if fits {
                model.push_back((kind, iface, seq, bytes));
                held += HDR + len;
            } else {
                refused += 1;
            }
            seq = seq.wrapping_add(1);
            assert_eq!(r.refused, refused);
        } else {
            let cap = if a & 1 == 0 { out.len() } else { usize::from(b) };
            match r.pop(&mut out[..cap]) {
                Some(n) => {
                    let want = model.pop_front().expect("a record never pushed");
                    let got = record(&out[..n]).expect("a record the relay wrote");
                    assert_eq!((got.0, got.1, got.2, got.3), (want.0, want.1, want.2, &want.3[..]));
                    held -= n;
                }
                None => assert!(model.front().is_none_or(|w| HDR + w.3.len() > cap)),
            }
        }
        assert!(held <= CAPACITY);
    }
});
