//! An array or a vector a crypto call reads from a program, refused by a
//! fault, is wiped before the refusal: the buffer the bytes were copied
//! into reads all zero once the reader answers EFAULT, and a read that
//! succeeds is wiped by the call that holds it, not by the reader.

use crate::model::{bytes, unmap, Space, PAGE, USER_RW};
use crate::smp::SERVE_UNIT;
use crate::syscall::dispatch::crypto::{wipes_of_a_refused_read, wipes_of_a_vec_read};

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

#[test]
fn a_vector_read_a_fault_cuts_short_is_wiped_before_efault() {
    let space = Space::fresh();
    // One serve unit and a page: the copy serves once, after the unit,
    // and the last page goes there, after every page passed the check.
    let pages = SERVE_UNIT as u64 / PAGE + 1;
    for p in 0..pages {
        bytes(space.map(BASE + p * PAGE, PAGE, USER_RW, true), PAGE).fill(0x5A);
    }
    let (len, last) = (pages * PAGE, BASE + (pages - 1) * PAGE);
    let arm = || {
        bytes(space.map(last, PAGE, USER_RW, true), PAGE).fill(0x5A);
        space.on_serve(move |n| {
            if n == pages as usize + 1 {
                unmap(last);
            }
        });
    };
    for (who, (got, wipes)) in
        ["primitives", "aead"].into_iter().zip(wipes_of_a_vec_read(BASE, len, len as usize, &arm))
    {
        assert_eq!(got, Err(-14), "the {who} reader");
        assert_eq!(wipes, (1, len as usize, true), "the {who} reader");
    }
    let whole = || {
        bytes(space.map(last, PAGE, USER_RW, true), PAGE).fill(0x5A);
        space.on_serve(|_| {});
    };
    for (who, (got, wipes)) in
        ["primitives", "aead"].into_iter().zip(wipes_of_a_vec_read(BASE, len, len as usize, &whole))
    {
        assert_eq!(got, Ok(len as usize), "the {who} reader");
        assert_eq!(wipes.0, 0, "a vector that read was wiped by the {who} reader");
    }
}
