// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../src/arch/cpu_random/available.rs"]
pub mod available;

#[path = "../../../../../../../src/arch/cpu_random/read.rs"]
pub mod read;

pub(crate) use available::{entropy_available, random_available};
pub(crate) use read::{entropy_u64, random_u64};
