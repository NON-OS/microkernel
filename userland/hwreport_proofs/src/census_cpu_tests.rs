// NONOS Operating System (AGPL-3.0-or-later)
//! The census line of the CPUs: the boot CPU alone, said plainly, when the
//! firmware lists no processors; all the listed CPUs up; or some missing.

#[path = "../../../src/hardware/boot_census/cpu_line.rs"]
mod cpu_line;

use cpu_line::{cpu_line, cpus_up};

fn line(listed: bool, planned: usize, online: usize) -> String {
    let mut v = Vec::new();
    cpu_line(listed, planned, online, &mut |b| v.extend_from_slice(b));
    String::from_utf8(v).unwrap()
}

#[test]
fn no_processor_list_is_one_cpu_said_plainly() {
    let want = "[CENSUS] cpu up expected=1 up=1 why=one CPU: firmware lists no others";
    assert_eq!(line(false, 1, 1), want);
}

#[test]
fn every_listed_cpu_running_is_up() {
    assert_eq!(line(true, 8, 8), "[CENSUS] cpu up expected=8 up=8");
    assert_eq!(line(true, 256, 256), "[CENSUS] cpu up expected=256 up=256");
}

#[test]
fn a_listed_cpu_that_did_not_start_is_missing() {
    let want =
        "[CENSUS] cpu missing expected=4 up=3 why=some CPUs the firmware lists did not start";
    assert_eq!(line(true, 4, 3), want);
}

#[test]
fn the_line_says_up_just_where_the_summary_counts_it_up() {
    for (listed, planned, online, up) in
        [(false, 1, 1, true), (true, 10, 10, true), (true, 10, 9, false), (true, 4, 5, true)]
    {
        assert_eq!(cpus_up(listed, planned, online), up);
        assert_eq!(line(listed, planned, online).starts_with("[CENSUS] cpu up "), up);
    }
}
