//! An array a crypto call reads from a program, refused by a fault, is
//! wiped before the refusal: the buffer the bytes were copied into reads
//! all zero once the reader answers EFAULT, and a read that succeeds is
//! wiped by the call that holds it, not by the reader.

use crate::model::{bytes, Space, PAGE, USER_RW};
use crate::syscall::dispatch::crypto::wipes_of_a_refused_read;

const BASE: u64 = 0x40_0000;

#[test]
fn a_key_read_that_faults_is_wiped_before_efault() {
    let space = Space::fresh();
    let frame = space.map(BASE, PAGE, USER_RW, true);
    bytes(frame, PAGE).fill(0x5A);
    // Across the end of the one page, and wholly past it.
    for at in [BASE + PAGE - 8, BASE + PAGE] {
        for (who, (got, wipes)) in
            ["primitives", "aead"].into_iter().zip(wipes_of_a_refused_read(at))
        {
            assert_eq!(got, Err(-14), "the {who} reader at {at:#x}");
            assert_eq!(wipes, (1, 32, true), "the {who} reader at {at:#x}");
        }
    }
}

#[test]
fn a_key_read_that_succeeds_is_left_to_its_call() {
    let space = Space::fresh();
    let frame = space.map(BASE, PAGE, USER_RW, true);
    bytes(frame, PAGE).fill(0x5A);
    for (got, wipes) in wipes_of_a_refused_read(BASE) {
        assert!(got.is_ok_and(|k| k.iter().all(|&b| b == 0x5A)));
        assert_eq!(wipes.0, 0, "a key that read was wiped by its reader");
    }
}
