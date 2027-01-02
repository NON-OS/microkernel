// NONOS Operating System (AGPL-3.0-or-later)
//! What a CPU records of itself outside `arch`: its per-CPU block and its
//! descriptor, kept with the model core that recorded them.

pub const MAX_CPUS: usize = 16;

pub fn register_secondary(index: usize, hw_id: u32) {
    let register = || crate::cores::own(|core| core.registered = Some((index, hw_id)));
    crate::cores::check_in_slowly(index, register);
}

pub fn retire_secondary(index: usize) {
    let affinity = crate::arch::aarch64::boot::multicore::roster::affinity_of(index).unwrap();
    crate::cores::of(affinity, |core| core.registered = None);
}

/// The idle loop of a core that is up; secondary_proofs mounts the kernel's.
pub fn run_secondary(_: usize) -> ! {
    crate::cores::own(|core| core.up = true);
    loop {
        crate::cores::idle_cpu();
    }
}

#[path = "../../../src/smp/topology"]
pub mod topology {
    mod core_kind;
    mod core_kind_record;

    pub(crate) use core_kind::CoreKind;
    pub(crate) use core_kind_record::{core_kind, is_hybrid, record_core_kind};
}

pub mod percpu {
    pub fn init_ap(index: usize) {
        crate::cores::own(|core| core.block = Some(index));
    }
}
