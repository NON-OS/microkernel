// NONOS Operating System (AGPL-3.0-or-later)
//! Arena placement: stepping past the stage and framebuffer ranges it would
//! overlap, and refusing an arena that runs past RAM.

use super::*;

#[test]
fn the_arena_steps_past_what_it_would_overlap() {
    let stage = (RAM + 0x0500_0000, 0x10_0000);
    let fb = (RAM + 0x0800_0000, 0x0100_0000);
    let avoid = [fb, stage];
    // Lands on the stage, then past it onto the framebuffer, then past that.
    let at = place(RAM + 0x0480_0000, 64 * MIB, RAM, RAM_END, &avoid).unwrap();
    assert_eq!(at, RAM + 0x0900_0000);
    for (b, l) in avoid {
        assert!(at + 64 * MIB <= b || b + l <= at);
    }
    // Ranges below, or empty, are no obstacle.
    assert_eq!(
        place(RAM + 0x0600_0000, MIB, RAM, RAM_END, &[stage, (RAM + 0x0600_0000, 0)]),
        Some(RAM + 0x0600_0000)
    );
    // Touching is not overlapping.
    assert_eq!(place(RAM + 0x0510_0000, MIB, RAM, RAM_END, &[stage]), Some(RAM + 0x0510_0000));
    assert_eq!(place(RAM + 0x04F0_0000, MIB, RAM, RAM_END, &[stage]), Some(RAM + 0x04F0_0000));
    assert_eq!(place(RAM + 0x04F0_0000, MIB + 1, RAM, RAM_END, &[stage]), Some(RAM + 0x0510_0000));
}

#[test]
fn an_arena_past_ram_is_refused() {
    assert_eq!(place(RAM_END - 32 * MIB, 64 * MIB, RAM, RAM_END, &[]), None);
    assert_eq!(place(RAM_END - 64 * MIB, 64 * MIB, RAM, RAM_END, &[]), Some(RAM_END - 64 * MIB));
    assert_eq!(place(u64::MAX - 10, MIB, RAM, u64::MAX, &[]), None);
    let wall = (RAM, RAM_END - RAM - MIB);
    assert_eq!(place(RAM, 2 * MIB, RAM, RAM_END, &[wall]), None, "past the last range, out of RAM");
}
