// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/aarch64/gic/` this crate reaches, each included by #[path].

pub mod distributor;

pub fn gicdistributor_new(base: u64) -> distributor::device::GicDistributor {
    distributor::device::GicDistributor::new(base)
}
