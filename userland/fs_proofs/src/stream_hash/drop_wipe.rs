/*
 * A hash an import let go zeroes what it held (import_feed/hash.rs): fed
 * fewer bytes than a block, its block holds them, and once its drop has
 * run in place the block and the state words read all zero. The bytes fed
 * are a test pattern, compared with zero only.
 */

use super::hash::PinHash;
use core::mem::ManuallyDrop;

#[test]
fn a_dropped_hash_reads_all_zero_where_its_bytes_were() {
    for fed in [1usize, 63, 64, 127] {
        let mut hash = PinHash::new();
        hash.update(&vec![0xA5; fed]);
        assert!(hash.buf.iter().any(|&b| b != 0) || fed % 64 == 0, "the block holds what was fed");
        let mut held = ManuallyDrop::new(hash);
        // SAFETY: `held` owns the hash and is never used as one again; only
        // its plain arrays, which need no drop, are read after.
        unsafe { core::ptr::drop_in_place(&mut *held) };
        // SAFETY: the arrays are still owned by `held`, whose memory lives
        // to the end of this test; plain integers have no invariant.
        let (buf, h) = unsafe {
            (
                core::ptr::addr_of!(held.buf).read_volatile(),
                core::ptr::addr_of!(held.h).read_volatile(),
            )
        };
        assert!(buf.iter().all(|&b| b == 0), "{fed} bytes fed: the block outlived its hash");
        assert!(h.iter().all(|&w| w == 0), "{fed} bytes fed: the state outlived its hash");
    }
}

#[test]
fn a_finished_hash_is_the_same_digest() {
    use sha2::{Digest, Sha256};
    let data: Vec<u8> = (0..1000u32).map(|i| i as u8).collect();
    let mut hash = PinHash::new();
    hash.update(&data);
    assert_eq!(hash.finish().as_slice(), Sha256::digest(&data).as_slice());
}
