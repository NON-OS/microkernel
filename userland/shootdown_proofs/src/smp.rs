// NONOS Operating System (AGPL-3.0-or-later)
//! The CPUs of the mounted kernel files: how many are online, and the space
//! the one under test runs.

use std::cell::Cell;

pub const MAX_CPUS: usize = 64;

thread_local! {
    pub static ONLINE: Cell<usize> = const { Cell::new(2) };
}

pub fn cpus_online() -> usize {
    ONLINE.get()
}

/// The CPUs are online in order, so the last ones are not.
pub fn cpu_is_online(cpu: usize) -> bool {
    cpu < cpus_online()
}

pub mod percpu {
    use std::sync::atomic::AtomicU32;

    pub struct PerCpuData {
        pub tlb_flush_pending: AtomicU32,
    }

    /// The one CPU that answers rounds here.
    pub static TARGET: PerCpuData = PerCpuData { tlb_flush_pending: AtomicU32::new(0) };

    /// The marks of a whole machine, for the reader of them.
    pub static MARKS: [PerCpuData; super::MAX_CPUS] =
        [const { PerCpuData { tlb_flush_pending: AtomicU32::new(0) } }; super::MAX_CPUS];

    pub fn get(cpu: usize) -> Option<&'static PerCpuData> {
        MARKS.get(cpu)
    }

    pub fn try_current() -> Option<&'static PerCpuData> {
        Some(&TARGET)
    }

    pub const RUNNING: u32 = 7;

    pub fn active_asid() -> u32 {
        RUNNING
    }
}
