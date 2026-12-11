// NONOS Operating System (AGPL-3.0-or-later)
//! The addresses a process hands names off Direct: in 240.0.0.0/8 only, one
//! per name for the life of the process, never one for two names.

use crate::name_map::{address_of, index_of, NameMap, FIRST_OCTET, NAMES_MAX};

#[test]
fn addresses_run_from_240_0_0_1_to_240_255_255_255() {
    assert_eq!(address_of(0), [240, 0, 0, 1]);
    assert_eq!(address_of(255), [240, 0, 1, 0]);
    assert_eq!(address_of(NAMES_MAX - 1), [240, 255, 255, 255]);
    for i in [0, 1, 255, 65_535, NAMES_MAX - 1] {
        assert_eq!(index_of(address_of(i)), Some(i), "index {i}");
    }
}

#[test]
fn an_address_outside_the_range_stands_for_no_name() {
    assert_eq!(index_of([240, 0, 0, 0]), None);
    assert_eq!(index_of([239, 255, 255, 255]), None);
    assert_eq!(index_of([241, 0, 0, 1]), None);
    assert_eq!(index_of([10, 0, 0, 1]), None);
    assert_eq!(FIRST_OCTET, 240);
}

#[test]
fn a_name_keeps_its_address_whatever_its_case_or_trailing_dot() {
    let mut m = NameMap::new();
    let a = m.map("Example.org").expect("room");
    assert_eq!(m.map("example.org"), Some(a));
    assert_eq!(m.map("EXAMPLE.ORG."), Some(a));
    assert_eq!(m.name(a), Some("Example.org"));
}

#[test]
fn two_names_never_share_an_address() {
    let mut m = NameMap::new();
    let a = m.map("a.example").expect("room");
    let b = m.map("b.example").expect("room");
    assert_ne!(a, b);
    assert_eq!(m.name(a), Some("a.example"));
    assert_eq!(m.name(b), Some("b.example"));
}

#[test]
fn an_address_never_handed_out_names_nothing() {
    let mut m = NameMap::new();
    let a = m.map("only.example").expect("room");
    assert_eq!(m.name(address_of(1)), None);
    assert_eq!(m.name([93, 184, 216, 34]), None);
    assert_eq!(index_of(a), Some(0));
}
