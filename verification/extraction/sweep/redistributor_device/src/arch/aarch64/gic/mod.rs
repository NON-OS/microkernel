// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/aarch64/gic/` this crate reaches, each included by #[path].

pub mod redistributor;

pub fn gicredistributor_new(base: u64) -> redistributor::device::GicRedistributor {
    redistributor::device::GicRedistributor::new(base)
}
