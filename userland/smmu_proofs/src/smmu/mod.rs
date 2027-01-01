// NONOS Operating System (AGPL-3.0-or-later)
//! The SMMUv3 driver of the kernel, unmodified, over the unit and the frames
//! of `bench`. Only its waits are those of the bench: the unit runs while the
//! driver waits for it.

#[cfg(test)]
#[path = "../../../../src/arch/aarch64/iommu/smmu"]
mod driver {
    pub(super) mod backend {
        mod devices;
        mod domains;
        mod mapping;
        pub use devices::{attach_device, detach_device};
        pub use domains::{allocate_domain, free_domain};
        pub use mapping::{map, unmap};
    }
    mod cmdq;
    mod cmdq_sync;
    mod domain;
    use super::encode;
    mod eventq;
    mod frame;
    mod gerror;
    mod init;
    mod irq;
    mod mmio;
    mod pgtable;
    mod pgtable_unmap;
    mod refusal;
    mod regs;
    mod reset;
    mod state;
    mod ste_write;
    mod stream_rule;
    mod strtab;
    mod strtab_write;
    mod wait {
        pub(super) use crate::bench::{publish, until};
    }
    mod walk;
    mod window;

    pub use init::{bring_up, describe};
    pub use state::in_service_phandle;
    pub use window::described_window;
}

#[cfg(test)]
pub use driver::{backend::*, bring_up, describe, described_window, in_service_phandle};

// The kernel keeps these for its own driver, so outside the tests a few
// helpers have no caller.
#[path = "../../../../src/arch/aarch64/iommu/smmu/encode/mod.rs"]
pub mod encode;
