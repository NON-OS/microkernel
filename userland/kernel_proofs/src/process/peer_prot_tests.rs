// NONOS Operating System (AGPL-3.0-or-later)
//! MkPeerMap and MkPeerProtect refuse a guest page that is writable and
//! executable at once, on the kernel's own bits, whatever else is set.

use super::peer_prot::{wx_refused, PROT_EXEC, PROT_NONE, PROT_WRITE};

/// The lazy bit MkPeerMap carries beside the protection (lazy/mod.rs).
const LAZY: u64 = 1 << 3;

#[test]
fn writable_and_executable_together_is_refused() {
    assert!(wx_refused(PROT_WRITE | PROT_EXEC));
    assert!(wx_refused(PROT_WRITE | PROT_EXEC | LAZY));
    assert!(wx_refused(PROT_WRITE | PROT_EXEC | PROT_NONE));
}

#[test]
fn every_other_protection_is_allowed() {
    for prot in [0, PROT_WRITE, PROT_EXEC, PROT_NONE, PROT_WRITE | LAZY, PROT_EXEC | LAZY] {
        assert!(!wx_refused(prot), "{prot:#x}");
    }
}

#[test]
fn the_rule_is_exactly_both_bits_for_every_combination() {
    for prot in 0u64..64 {
        let both = prot & PROT_WRITE != 0 && prot & PROT_EXEC != 0;
        assert_eq!(wx_refused(prot), both, "{prot:#x}");
    }
}

#[test]
fn the_bits_are_the_ones_the_kernel_maps() {
    // peer_protect::perms_of turns these bits into WRITE and EXECUTE; the
    // rule must name the same two, and NONE must be neither.
    assert_eq!(PROT_WRITE, 1);
    assert_eq!(PROT_EXEC, 2);
    assert_eq!(PROT_NONE & (PROT_WRITE | PROT_EXEC), 0);
}
