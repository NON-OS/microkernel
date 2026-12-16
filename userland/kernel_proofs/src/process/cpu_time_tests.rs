// NONOS Operating System (AGPL-3.0-or-later)
//! CPU time as the kernel keeps it (process/core/cpu_time.rs): a CPU
//! charges the pid it records for exactly the time it ran, through switches,
//! halts and a switch that did not happen; a group keeps the time of the
//! threads that left the table, so its sum never goes down.

use super::cpu_time::{group_ns, heir, slice_ns, CpuRecord, CpuTime};

/// A table of blocks: (pid, group, time).
type Table = Vec<(u32, u32, CpuTime)>;

fn charge(table: &Table, (pid, ns): (u32, u64)) {
    if let Some((_, _, t)) = table.iter().find(|(p, _, _)| *p == pid) {
        t.charge(ns);
    }
}

fn group_of(table: &Table, group: u32) -> u64 {
    group_ns(group, table.iter().map(|(_, g, t)| (*g, t)))
}

/// `terminate_process`: the block leaves, its share to its heir.
fn remove(table: &mut Table, pid: u32) {
    let Some(pos) = table.iter().position(|(p, _, _)| *p == pid) else { return };
    let (_, group, gone) = table.remove(pos);
    if let Some(h) = heir(group, table.iter().map(|(p, g, t)| (*p, *g, t))) {
        h.inherit(&gone);
    }
}

fn table(rows: &[(u32, u32)]) -> Table {
    rows.iter().map(|&(p, g)| (p, g, CpuTime::default())).collect()
}

#[test]
fn a_cpu_charges_each_pid_the_time_it_ran() {
    let t = table(&[(10, 10), (11, 10), (20, 20)]);
    let cpu = CpuRecord::unset();
    assert_eq!(cpu.hand_to(10, 100), (0, 100), "nothing recorded before");
    charge(&t, cpu.hand_to(11, 250));
    charge(&t, cpu.hand_to(20, 300));
    charge(&t, cpu.hand_to(0, 1_000));
    assert_eq!([t[0].2.ran_ns(), t[1].2.ran_ns(), t[2].2.ran_ns()], [150, 50, 700]);
}

#[test]
fn a_halt_is_no_ones_time() {
    let t = table(&[(10, 10)]);
    let cpu = CpuRecord::unset();
    cpu.hand_to(10, 0);
    // idle_enter settles, idle_leave restarts, then the pid runs on.
    charge(&t, cpu.hand_to(cpu.pid(), 40));
    cpu.restart(1_000);
    charge(&t, cpu.hand_to(0, 1_010));
    assert_eq!(t[0].2.ran_ns(), 50);
}

#[test]
fn a_switch_that_did_not_happen_is_charged_to_the_pid_that_ran() {
    let t = table(&[(10, 10), (11, 11)]);
    let cpu = CpuRecord::unset();
    cpu.hand_to(10, 0);
    let (before, ran) = cpu.hand_to(11, 30);
    charge(&t, (before, ran));
    cpu.hand_back(before);
    charge(&t, cpu.hand_to(0, 100));
    assert_eq!((t[0].2.ran_ns(), t[1].2.ran_ns()), (100, 0));
}

#[test]
fn a_clock_read_earlier_charges_nothing_and_a_count_never_wraps() {
    assert_eq!(slice_ns(500, 400), 0);
    assert_eq!(slice_ns(400, 500), 100);
    let cpu = CpuRecord::unset();
    cpu.hand_to(7, 900);
    assert_eq!(cpu.hand_to(0, 800), (7, 0));
    let t = CpuTime::default();
    t.charge(u64::MAX - 1);
    t.charge(5);
    assert_eq!(t.ran_ns(), u64::MAX);
    let heir = CpuTime::default();
    heir.charge(5);
    heir.inherit(&t);
    assert_eq!(heir.group_share(), u64::MAX);
    assert_eq!(group_ns(1, [(1, &t), (1, &heir)].into_iter()), u64::MAX);
}

#[test]
fn the_time_of_a_group_holds_its_threads_after_they_leave() {
    let mut t = table(&[(10, 10), (11, 10), (12, 10), (20, 20)]);
    for (pid, ns) in [(10, 1), (11, 20), (12, 300), (20, 4_000)] {
        charge(&t, (pid, ns));
    }
    assert_eq!(group_of(&t, 10), 321);
    remove(&mut t, 11);
    assert_eq!(group_of(&t, 10), 321, "a thread left");
    // A leader that ends before its threads: its share goes to one of them.
    remove(&mut t, 10);
    assert_eq!(group_of(&t, 10), 321, "the leader left");
    charge(&t, (12, 1_000));
    assert_eq!(group_of(&t, 10), 1_321);
    assert_eq!(group_of(&t, 20), 4_000, "another group is not touched");
    remove(&mut t, 12);
    assert_eq!(group_of(&t, 10), 0, "the last thread takes nothing with it to another group");
    assert_eq!(group_of(&t, 20), 4_000);
}

#[test]
fn the_heir_is_the_leader_else_a_member_of_the_same_group() {
    let t = table(&[(20, 20), (11, 10), (10, 10), (12, 10)]);
    let rows = || t.iter().map(|(p, g, b)| (*p, *g, b));
    assert!(core::ptr::eq(heir(10, rows()).unwrap(), &t[2].2), "the leader");
    let t = table(&[(20, 20), (11, 10), (12, 10)]);
    let rows = || t.iter().map(|(p, g, b)| (*p, *g, b));
    assert!(core::ptr::eq(heir(10, rows()).unwrap(), &t[1].2), "a member");
    assert!(heir(30, rows()).is_none(), "no member left");
}
