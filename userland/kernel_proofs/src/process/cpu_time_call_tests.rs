// NONOS Operating System (AGPL-3.0-or-later)
//! MkCpuTime takes only its two selectors, and its answer never reads as an
//! errno (syscall/microkernel/time/cpu_time_rule.rs).

use super::cpu_time_rule::{answer, whole_group, CPU_TIME_PROCESS, CPU_TIME_THREAD};

#[test]
fn mk_cpu_time_takes_its_two_selectors_and_nothing_else() {
    assert_eq!(whole_group(CPU_TIME_THREAD), Some(false));
    assert_eq!(whole_group(CPU_TIME_PROCESS), Some(true));
    for other in [2, 3, u64::from(u32::MAX), 1 << 32, u64::MAX] {
        assert_eq!(whole_group(other), None, "{other}");
    }
    assert_eq!(answer(42), 42);
    assert_eq!(answer(u64::MAX), i64::MAX, "never read as an errno");
}
