// NONOS Operating System (AGPL-3.0-or-later)
use super::munmap_rule::{said, unsaid, SAID_PER_PROGRAM};

#[test]
fn the_first_unmaps_of_a_program_are_said_and_no_more() {
    assert_eq!(SAID_PER_PROGRAM, 8);
    let lines = (0..250u32).filter(|&before| said(before)).count();
    assert_eq!(lines, 8, "a PHP case of 250 unmaps says 8");
    assert!(said(0) && said(7) && !said(8) && !said(u32::MAX));
}

#[test]
fn the_end_line_counts_every_unmap_no_line_said() {
    assert_eq!(unsaid(0), 0);
    assert_eq!(unsaid(8), 0, "a program of 8 unmaps leaves no end line");
    assert_eq!(unsaid(9), 1);
    assert_eq!(unsaid(250), 242);
    for n in 0..300u32 {
        let lines = (0..n).filter(|&before| said(before)).count() as u32;
        assert_eq!(lines + unsaid(n), n, "said and counted add up at {n}");
    }
    assert_eq!(unsaid(u32::MAX), u32::MAX - 8);
}
