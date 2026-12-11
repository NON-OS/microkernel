// NONOS Operating System (AGPL-3.0-or-later)
//! The arm64 frame: what a handler is entered with, where the frame and its
//! frame record land, and that rt_sigreturn reads back exactly what was
//! interrupted, whatever bytes the guest left beside them.

use crate::sigframe::{Entry, INFO_LEN};
use crate::sigframe_arm64::{build, returned, returned_mask, returned_stack, FRAME_SIZE, WORDS};

fn regs() -> [u64; WORDS] {
    let mut r = [0u64; WORDS];
    for (i, x) in r.iter_mut().enumerate() {
        *x = 0x1111_0000 + i as u64;
    }
    r[31] = 0x7fff_0000_0f08; // sp, deliberately not 16-aligned
    r[32] = 0x40_1000; // pc
    r[33] = 0x6000_0c00; // pstate: Z and C, BTYPE set
    r
}

fn entry(info: &[u8; INFO_LEN], alt_top: Option<u64>) -> Entry<'_> {
    Entry {
        handler: 0x40_2000,
        restorer: 0x40_3000,
        signum: 11,
        blocked: 0x8000_0000_0000_0001,
        alt_top,
        stack: [0x7000_0000, 2, 0x8000],
        info,
    }
}

#[test]
fn linux_v6_12_layout() {
    // siginfo 128, then the ucontext: mcontext at +176, records at +288.
    assert_eq!(FRAME_SIZE, 128 + 176 + 288 + 4096);
}

#[test]
fn a_handler_starts_as_arm64_linux_starts_one() {
    let info = [7u8; INFO_LEN];
    let r = regs();
    let (record, rec, frame, buf, out) = build(&r, &entry(&info, None)).unwrap();
    assert_eq!(record % 16, 0);
    assert_eq!(frame % 16, 0);
    assert!(record + 16 <= r[31], "the record stays below the interrupted sp");
    assert!(frame + FRAME_SIZE as u64 <= record, "the frame stays below the record");
    assert_eq!(rec[..8], r[29].to_le_bytes());
    assert_eq!(rec[8..], r[30].to_le_bytes());
    assert_eq!(&buf[..INFO_LEN], &info[..]);
    assert_eq!((out[0], out[1], out[2]), (11, frame, frame + 128));
    assert_eq!((out[29], out[30], out[31], out[32]), (record, 0x40_3000, frame, 0x40_2000));
    assert_eq!(out[33], 0x6000_0000, "BTYPE cleared, the flags kept");
    assert_eq!(out[3..29], r[3..29], "the other registers are the interrupted ones");
}

#[test]
fn rt_sigreturn_reads_back_the_interrupted_registers_mask_and_stack() {
    let info = [0u8; INFO_LEN];
    let r = regs();
    let (_, _, _, buf, _) = build(&r, &entry(&info, None)).unwrap();
    assert_eq!(returned(&buf), Some(r));
    assert_eq!(returned_mask(&buf), Some(0x8000_0000_0000_0001));
    assert_eq!(returned_stack(&buf), Some([0x7000_0000, 2, 0x8000]));
}

#[test]
fn the_alternate_stack_is_used_when_given() {
    let info = [0u8; INFO_LEN];
    let (record, _, frame, _, out) = build(&regs(), &entry(&info, Some(0x5000_0000))).unwrap();
    assert_eq!(record, 0x5000_0000 - 16);
    assert!(frame < record && out[31] == frame);
}

#[test]
fn a_stack_too_low_for_a_frame_is_refused() {
    let info = [0u8; INFO_LEN];
    let mut r = regs();
    r[31] = FRAME_SIZE as u64;
    assert!(build(&r, &entry(&info, None)).is_none());
    r[31] = 0;
    assert!(build(&r, &entry(&info, None)).is_none());
}

#[test]
fn short_or_hostile_bytes_never_panic() {
    for len in [0, 1, 128, 304, 559, FRAME_SIZE - 1] {
        let b = vec![0xA5u8; len];
        let _ = (returned(&b), returned_mask(&b), returned_stack(&b));
    }
    assert!(returned(&vec![0u8; 304 + 8 + 34 * 8 - 1]).is_none());
}
