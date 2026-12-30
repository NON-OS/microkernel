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

const RECORD: &str =
    include_str!("../../../../src/syscall/microkernel/memory/accounting/record_munmap.rs");

/// Every program keeps its own count on its block, however many run: a
/// desktop boot runs more than a table of 64 places held, and each program
/// past it had every unmap said, a line each, a million in one share.
#[test]
fn each_of_many_programs_says_only_its_first_unmaps() {
    let programs: Vec<super::pcb_mapped::Mapped> = (0..200).map(|_| Default::default()).collect();
    for p in &programs {
        p.mapped(300 * 4096);
    }
    let mut lines = 0;
    for _ in 0..300 {
        for p in &programs {
            let (_, before) = p.unmapped(4096);
            lines += usize::from(said(before));
        }
    }
    assert_eq!(lines, 200 * 8);
    for p in &programs {
        assert_eq!(unsaid(p.take().1), 300 - 8);
        assert_eq!(p.take(), (0, 0), "counted from zero again");
    }
    assert!(RECORD.contains("owner.mapped.unmapped(size)"));
    assert!(!RECORD.contains("OWNERS"), "no table of places to run out of");
}

#[test]
fn the_bytes_of_a_program_go_up_and_down_with_its_mappings() {
    let p = super::pcb_mapped::Mapped::new();
    assert_eq!(p.mapped(8192), 8192);
    assert_eq!(p.unmapped(4096), (4096, 0));
    assert_eq!(p.unmapped(8192), (0, 1), "never below zero");
    assert_eq!(p.mapped(4096), 4096);
    assert_eq!(p.bytes(), 4096);
    assert_eq!(p.take(), (4096, 2), "what it still held, given back at its end");
    assert_eq!(p.bytes(), 0);
}

/// What an ended program still held goes back to the system total: the
/// total of a test share otherwise climbed by every run that ended mapped,
/// past the memory of the machine. A thread's mappings are its program's.
#[test]
fn an_ended_program_gives_back_what_it_held_and_threads_count_on_their_program() {
    assert!(RECORD.contains("let (held, unmaps) = pcb.mapped.take();"));
    assert!(RECORD.contains("Some(v.saturating_sub(held))"));
    assert!(RECORD.contains("match holder(pid) {"));
    assert!(STATE.contains("crate::process::core::PROCESS_TABLE.find_by_pid(group).or(Some(pcb))"));
    assert!(MMAP.contains("let total = match holder(pid) {"));
}

const STATE: &str = include_str!("../../../../src/syscall/microkernel/memory/accounting/state.rs");
const MMAP: &str =
    include_str!("../../../../src/syscall/microkernel/memory/accounting/record_mmap.rs");
