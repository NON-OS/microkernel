// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../src/arch/cpu_random/available.rs"]
pub mod available;

pub(crate) use available::{entropy_available, random_available};
