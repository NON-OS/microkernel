// NONOS Operating System (AGPL-3.0-or-later)
//! A round skips a CPU that left the process, which is right only if nothing
//! old is left there for when it comes back.

use crate::switching::{leaves_a_stale_entry, Machine};

const X86_64: Machine = Machine { tagged: false, reaches_all: false, recorded_first: true };
const AARCH64: Machine = Machine { tagged: true, reaches_all: true, recorded_first: true };

#[test]
fn a_cpu_that_comes_back_finds_nothing_old() {
    assert!(!leaves_a_stale_entry(&X86_64), "the load of the root dropped it");
    assert!(!leaves_a_stale_entry(&AARCH64), "the originator dropped it");
}

#[test]
fn mutant_tagged_entries_no_invalidation_reaches() {
    assert!(leaves_a_stale_entry(&Machine { tagged: true, ..X86_64 }));
    assert!(leaves_a_stale_entry(&Machine { reaches_all: false, ..AARCH64 }));
}

#[test]
fn mutant_space_recorded_after_its_root_is_loaded() {
    assert!(leaves_a_stale_entry(&Machine { recorded_first: false, ..X86_64 }));
}
