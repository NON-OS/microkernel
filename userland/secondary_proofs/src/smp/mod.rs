// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel's descriptors, wake and idle loop, over the model cores.

pub const MAX_CPUS: usize = 16;

#[path = "../../../../src/smp/ap/aarch64.rs"]
mod ap;
#[path = "../../../../src/smp/boot_claim.rs"]
mod boot_claim;
#[path = "../../../../src/smp/cpu_descriptor.rs"]
mod cpu_descriptor;
#[path = "../../../../src/smp/cpu_stage.rs"]
mod cpu_stage;
#[path = "../../../../src/smp/ipi_handler.rs"]
mod ipi_handler;
#[path = "../../../../src/smp/types.rs"]
pub mod types;

pub use ap::run_secondary;
pub use cpu_stage::Stage;
pub use ipi_handler::{
    handle_panic_ipi, handle_stop_ipi, send_reschedule_ipi, wake_idle_cpu,
    wake_idle_cpu_for_background,
};

#[test]
fn only_a_claimed_start_counts_as_entered() {
    use boot_claim::{BootClaim, ABANDONED, ENTERED, PARKED, PARK_ASKED, WAITING};
    use std::sync::atomic::AtomicU32;
    let entered = |word| BootClaim(AtomicU32::new(word)).entered();
    assert!([ENTERED, PARK_ASKED, PARKED].into_iter().all(entered));
    assert!(![WAITING, ABANDONED].into_iter().any(entered));
    let slot = BootClaim(AtomicU32::new(ABANDONED));
    slot.arm();
    assert_eq!(slot.0.into_inner(), WAITING);
}

pub mod state {
    use super::types::CpuDescriptor;
    use std::sync::atomic::AtomicUsize;

    pub static CPU_DESCRIPTORS: [CpuDescriptor; super::MAX_CPUS] =
        [const { CpuDescriptor::new() }; super::MAX_CPUS];
    pub static CPUS_ONLINE: AtomicUsize = AtomicUsize::new(crate::machine::CORES);

    pub fn cpu_count() -> usize {
        crate::machine::CORES
    }
}

mod cpu {
    use super::state::CPU_DESCRIPTORS;
    use super::types::CpuDescriptor;

    pub use crate::machine::cpu_id;

    pub fn current_cpu() -> &'static CpuDescriptor {
        &CPU_DESCRIPTORS[cpu_id()]
    }
    pub fn get_cpu(id: usize) -> Option<&'static CpuDescriptor> {
        CPU_DESCRIPTORS.get(id)
    }
}

#[path = "../../../../src/smp/topology"]
pub mod topology {
    mod core_kind;
    pub(crate) use core_kind::CoreKind;

    /// Six efficiency cores, then four performance cores, as an M5 lists them.
    pub(crate) fn core_kind(cpu: usize) -> CoreKind {
        if cpu < 6 {
            CoreKind::Efficiency
        } else {
            CoreKind::Performance
        }
    }
    pub fn is_hybrid() -> bool {
        true
    }
}
