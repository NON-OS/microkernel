// NONOS Operating System (AGPL-3.0-or-later)
//! The built-in keyboard of an Apple machine in a kernel without its driver:
//! held for that, not said to be absent, and no fault of the boot.

use super::rule::{census, Class, Count, Facts, Seen, Tally};
use super::words::{reasons, render};

#[test]
fn a_keyboard_the_kernel_has_no_driver_for_is_held_and_named_so() {
    let held = Count { held: 1, held_why: Some("no driver here"), ..Count::default() };
    let f = Facts { keyboard: held, ..Facts::default() };
    let c = census(&f);
    let at = c.rows.iter().position(|r| r.class == Class::Keyboard).unwrap();
    assert_eq!(c.rows[at].seen, Seen::Held);
    let mut v = Vec::new();
    render(&c.rows[at], reasons(&f, &c)[at], &mut |b| v.extend_from_slice(b));
    assert_eq!(v, b"[CENSUS] keyboard held expected=0 up=0 why=no driver here");
    assert!(Tally::of(&c.rows).green());
}

#[test]
fn the_kernel_asks_for_it_on_every_machine() {
    let gather = include_str!("../../../src/hardware/boot_census/gather.rs");
    let at = gather.find("if crate::arch::apple_keyboard_undriven() {").expect("asked");
    assert!(gather[at..].contains("f.keyboard.held = f.keyboard.held.saturating_add(1);"));
}
