// NONOS Operating System (AGPL-3.0-or-later)
//! Where the kernel charges CPU time and hands it on (cpu_time_tests holds
//! the arithmetic): every switch, a switch put back, a halt, a CPU leaving
//! a dead process, the hand-started first process, the block leaving the
//! table under its write lock, the rows the table reads, and the call.

const SWITCH: &str = include_str!("../../../../src/process/scheduler/selection/switching.rs");
const PARK: &str = include_str!("../../../../src/process/exit/park.rs");
const IDLE: &str = include_str!("../../../../src/process/accounting/idle.rs");
const TERMINATE: &str = include_str!("../../../../src/process/core/table/ops.rs");
const FIRST: &str = include_str!("../../../../src/kernel_core/init/entry/microkernel_main.rs");
const TABLE: &str = include_str!("../../../../src/process/core/table/cpu_charge.rs");
const CALL: &str = include_str!("../../../../src/syscall/microkernel/time/cpu_time.rs");

fn at(src: &str, what: &str) -> usize {
    src.find(what).unwrap_or_else(|| panic!("{what:?} not in the kernel source"))
}

#[test]
fn a_switch_charges_the_pid_left_and_puts_the_record_back_when_it_returns() {
    let enter = at(SWITCH, "let undo = super::on_cpu_switch::enter(pid);");
    let hand = at(SWITCH, "let charged = crate::process::accounting::cpu_hand_to(pid);");
    let jump = at(SWITCH, "crate::arch::context::switch_to_user_pcb(pid);");
    assert!(enter < hand && hand < jump);
    let back = "super::on_cpu_switch::undo(undo);\n        crate::process::accounting::cpu_hand_back(charged);\n        return;";
    assert!(at(SWITCH, back) < jump, "the dead pid refused");
    let tail = "super::on_cpu_switch::undo(undo);\n    crate::process::accounting::cpu_hand_back(charged);\n}";
    assert!(jump < at(SWITCH, tail), "the arch layer refused");
}

#[test]
fn a_cpu_leaving_a_dead_process_charges_it_before_it_leaves_its_tables() {
    let clear = at(PARK, "clear_current_if(pid);");
    let charge = at(PARK, "crate::process::accounting::cpu_hand_to(0);");
    let leave = at(PARK, "leave_address_space();\n    // Off");
    assert!(clear < charge && charge < leave);
}

/* The tick drain writes the table from interrupt context only with the idle
 * mark up, so the charge that reads it must come before the mark. */
#[test]
fn a_halt_is_charged_before_the_idle_mark_and_restarted_without_the_table() {
    let enter = at(IDLE, "pub fn idle_enter() {\n    super::cpu_clock::cpu_settle();");
    let mark = at(IDLE, "accounting_idle.store(true, Ordering::Relaxed);");
    let leave = at(IDLE, "pub fn idle_leave() {\n    super::cpu_clock::restart();");
    assert!(enter < mark && mark < leave);
    let first = at(FIRST, "CURRENT_PID.store(init_pid, Ordering::SeqCst);");
    let hand = at(FIRST, "crate::process::accounting::cpu_hand_to(init_pid);");
    let adopt = at(FIRST, "crate::process::scheduler::selection::adopt_current(init_pid);");
    assert!(first < hand && hand < adopt);
}

#[test]
fn a_block_hands_its_time_to_its_group_under_the_write_lock() {
    let lock = at(TERMINATE, "let mut inner = self.inner.write();");
    let gone = at(TERMINATE, "let gone = inner.remove(pos);");
    let heir = at(TERMINATE, "if let Some(heir) = heir(gone.thread_group_id(), rest) {\n                    heir.inherit(&gone.cpu_time);");
    let end = at(TERMINATE, "        };\n        let Some(pcb) = removed");
    assert!(lock < gone && gone < heir && heir < end);
}

#[test]
fn the_table_charges_and_reads_the_pid_asked_and_sums_its_group_alone() {
    let charge = at(TABLE, "pub fn charge_cpu(");
    let read = at(TABLE, "pub fn cpu_ns(");
    let find = "self.inner.read().iter().find(|p| p.pid == pid)";
    assert!(charge < at(TABLE, find) && at(TABLE, find) < read);
    let me = at(TABLE, "let me = table.iter().find(|p| p.pid == pid)?;");
    let rows = at(TABLE, "table.iter().map(|p| (p.thread_group_id(), &p.cpu_time));");
    let sum = at(TABLE, "Some(group_ns(me.thread_group_id(), rows))");
    assert!(read < me && me < rows && rows < sum);
}

#[test]
fn the_call_refuses_a_bad_selector_first_and_charges_before_it_reads() {
    let first =
        "-> i64 {\n    let Some(group) = whole_group(selector) else {\n        return ERRNO_INVAL;";
    let refuse = at(CALL, first);
    let pid = at(CALL, "crate::process::current_pid()");
    let settle = at(CALL, "run_without_interrupts(crate::process::accounting::cpu_settle);");
    let read = at(CALL, "PROCESS_TABLE.cpu_ns(pid, group)");
    assert!(refuse < pid && pid < settle && settle < read);
}
