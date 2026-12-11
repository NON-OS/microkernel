// NONOS Operating System (AGPL-3.0-or-later)
//! The arm64 table maps the call of a guest to the x86_64 call of the same kernel
//! entry, and only to calls the x86_64 table has.

use crate::arm64_numbers::to_x86_64;

/// Pairs read from the two tables of Linux v6.12, the ones the start of a C library,
/// a shell and a compiler reach first.
const KNOWN: &[(u64, u64)] = &[
    (56, 257),  // openat
    (57, 3),    // close
    (63, 0),    // read
    (64, 1),    // write
    (79, 262),  // newfstatat
    (80, 5),    // fstat
    (93, 60),   // exit
    (94, 231),  // exit_group
    (96, 218),  // set_tid_address
    (98, 202),  // futex
    (113, 228), // clock_gettime
    (134, 13),  // rt_sigaction
    (135, 14),  // rt_sigprocmask
    (139, 15),  // rt_sigreturn
    (214, 12),  // brk
    (215, 11),  // munmap
    (220, 56),  // clone
    (221, 59),  // execve
    (222, 9),   // mmap
    (223, 221), // fadvise64_64, x86_64 fadvise64
    (226, 10),  // mprotect
    (260, 61),  // wait4
    (261, 302), // prlimit64
    (278, 318), // getrandom
    (435, 435), // clone3
];

#[test]
fn the_calls_a_program_starts_with_map_to_their_x86_64_numbers() {
    for &(arm, x86) in KNOWN {
        assert_eq!(to_x86_64(arm), Some(x86), "arm64 {arm}");
    }
}

#[test]
fn arm64_has_no_legacy_numbers_to_collide_and_nothing_maps_past_the_table() {
    let mut seen = std::collections::BTreeMap::new();
    for arm in 0..1024u64 {
        if let Some(x86) = to_x86_64(arm) {
            assert!(x86 < 548, "arm64 {arm} maps past x86_64's table to {x86}");
            assert!(seen.insert(x86, arm).is_none(), "two arm64 calls map to x86_64 {x86}");
        }
    }
    assert!(seen.len() >= 300, "only {} calls mapped", seen.len());
    // arm64 has no open, stat or fork: their x86_64 numbers are never reached.
    for legacy in [2u64, 4, 6, 57, 58, 85, 87] {
        assert!(!seen.contains_key(&legacy), "x86_64 {legacy} reached from arm64");
    }
}
