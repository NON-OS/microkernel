// NONOS Operating System (AGPL-3.0-or-later)

pub mod distributor;

pub fn gicdistributor_new(base: u64) -> distributor::device::GicDistributor {
    distributor::device::GicDistributor::new(base)
}
