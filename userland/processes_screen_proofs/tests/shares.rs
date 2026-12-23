// NONOS Operating System (AGPL-3.0-or-later)
//! The shares of the machine on more than one CPU: the boot CPU alone counts
//! the clock, and every CPU counts the ticks it spent.

use nonos_libc::ProcStatHeader;
use processes_screen_proofs::pm::State;

fn after(cpus: u32, user: u64, kernel: u64) -> (u8, u8, u8, u8) {
    let mut s = State::new().sys;
    let mut h = ProcStatHeader { cpus_online: cpus, total_ticks: 1000, ..Default::default() };
    s.update(&h);
    h.total_ticks += 100;
    h.user_ticks += user;
    h.kernel_ticks += kernel;
    s.update(&h);
    (s.busy_pct, s.user_pct, s.kernel_pct, s.idle_pct)
}

#[test]
fn a_share_is_of_every_cpu_together() {
    assert_eq!(after(1, 30, 20), (50, 30, 20, 50));
    assert_eq!(after(4, 100, 0), (25, 25, 0, 75), "one of four busy");
    assert_eq!(after(4, 200, 200), (100, 50, 50, 0));
    assert_eq!(after(3, 0, 0), (0, 0, 0, 100));
}

#[test]
fn the_parts_never_pass_the_whole() {
    assert_eq!(after(2, 180, 90), (100, 90, 10, 0), "ticks taken past the sample");
    let (busy, user, kernel, idle) = after(3, 100, 100);
    assert_eq!((user + kernel, busy + idle), (busy, 100));
}
