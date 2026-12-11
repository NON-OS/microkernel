// NONOS Operating System (AGPL-3.0-or-later)
//! What OP_USAGE tells a caller outside the hidden trees (NKA-2026-076): the
//! visible part exactly, and the Linux personality trees only to 256
//! names and 16 MiB, rounded up, so free space reads low, never high. Two
//! stores whose hidden trees differ inside one step answer that caller
//! alike; the exact totals stay for the trees' own caller.

use crate::files_fixture::{put, PID};
use crate::store::usage::{HIDDEN_BYTES_STEP, HIDDEN_FILES_STEP};
use crate::store::Store;

fn store(hidden_files: usize, hidden_bytes: usize) -> Store {
    let mut s = Store::new();
    for d in ["/linux-home", "/linux-home/0f", "/docs"] {
        s.mkdir(d, PID).unwrap();
    }
    put(&mut s, "/docs/a.txt", b"0123456789");
    for i in 0..hidden_files {
        let size = if i == 0 { hidden_bytes } else { 0 };
        put(&mut s, &format!("/linux-home/0f/f{i}"), &vec![b'w'; size]);
    }
    s
}

#[test]
fn a_stranger_sees_the_hidden_trees_only_to_a_step() {
    let (a, b) = (store(3, 777), store(40, 900_000));
    assert_eq!(a.usage_seen(), b.usage_seen(), "inside one step, the same answer");
    assert_ne!(a.usage(), b.usage(), "the exact totals differ");
    let (files, bytes, _) = a.usage_seen();
    let (vis_files, vis_bytes) = (2, 10u64);
    assert_eq!(files as u64, vis_files + HIDDEN_FILES_STEP);
    assert_eq!(bytes, vis_bytes + HIDDEN_BYTES_STEP);
}

#[test]
fn a_stranger_is_never_told_less_than_the_store_holds() {
    for (n, size) in [(0, 0), (1, 1), (255, 0), (256, 5), (257, 16 << 20), (2, (16 << 20) + 1)] {
        let s = store(n, size);
        let (exact_files, exact_bytes, max) = s.usage();
        let (files, bytes, seen_max) = s.usage_seen();
        assert!(files >= exact_files && bytes >= exact_bytes, "{n} {size}");
        assert!(files <= max.max(exact_files) && seen_max == max);
        assert!(bytes - exact_bytes < HIDDEN_BYTES_STEP, "{n} {size}");
    }
}

#[test]
fn free_space_reads_low_to_a_stranger_and_moves_with_what_is_held() {
    let (small, large) = (store(1, 1000), store(1, 5 << 20));
    let (budget, exact) = small.space(true);
    assert!(budget > 0 && exact <= budget);
    assert!(large.space(true).1 < exact, "holding more leaves less free");
    for s in [&small, &large] {
        let ((b, exact), (b_seen, seen)) = (s.space(true), s.space(false));
        assert_eq!(b, b_seen, "the budget is no secret");
        assert!(seen <= exact && exact - seen < HIDDEN_BYTES_STEP);
        assert_eq!(seen % HIDDEN_BYTES_STEP, 0);
    }
    assert_eq!(small.space(false), large.space(false), "inside one step, the same answer");
}
