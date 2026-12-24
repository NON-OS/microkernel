// NONOS Operating System (AGPL-3.0-or-later)
//! The guard of the SSD: any Identify page, then any reads asked for. No
//! panic; a namespace taken has blocks of 4096 bytes and no more bytes than
//! 64 bits count; a read let through is one block or two, each inside the
//! namespace, in 128-bit arithmetic; and any other gives its buffer back.

#![no_main]

use apple_proofs::apple::ans_command::Buffer;
use apple_proofs::apple::ans_namespace::Namespace;
use libfuzzer_sys::fuzz_target;

fn number(b: &[u8]) -> u64 {
    // Near 0, near the top, or anything.
    let v = u64::from_le_bytes(b[1..9].try_into().unwrap());
    match b[0] % 3 {
        0 => v % 32,
        1 => u64::MAX - v % 32,
        _ => v,
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((head, ops)) = data.split_at_checked(16) else { return };
    let mut page = [0; 192];
    page[..8].copy_from_slice(&number(head).to_le_bytes());
    (page[25], page[26]) = (head[9], head[10]);
    let at = 128 + 4 * usize::from(head[10] & 15);
    page[at..at + 4].copy_from_slice(&head[11..15]);
    let Ok(n) = Namespace::parse(&page) else { return };
    assert_eq!((head[11], head[12], head[13]), (0, 0, 12));
    assert!(n.blocks() > 0 && u128::from(n.blocks()) * 4096 <= u128::from(u64::MAX));
    for op in ops.chunks_exact(18) {
        let lba = if op[0] & 0x80 == 0 { number(op) } else { n.blocks() - number(op) % n.blocks() };
        let (pa, len) = (number(&op[8..]) << 12, u64::from(op[17] % 4) * 4096);
        // SAFETY: nothing is ever read or written at the address.
        let Some(b) = (unsafe { Buffer::new(pa, len) }) else {
            assert!(pa == 0 || !(1..3).contains(&(len / 4096)) || pa.checked_add(len).is_none());
            continue;
        };
        let inside = u128::from(lba) + u128::from(len / 4096) <= u128::from(n.blocks());
        match n.read(lba, b) {
            Ok(r) => assert!(inside && n.admits(&r).is_ok()),
            Err((_, b)) => assert!(!inside && b.pa() == pa),
        }
    }
});
