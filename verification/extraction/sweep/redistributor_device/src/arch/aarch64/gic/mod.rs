// NONOS Operating System (AGPL-3.0-or-later)

pub mod redistributor;

pub fn gicredistributor_new(base: u64) -> redistributor::device::GicRedistributor {
    redistributor::device::GicRedistributor::new(base)
}
