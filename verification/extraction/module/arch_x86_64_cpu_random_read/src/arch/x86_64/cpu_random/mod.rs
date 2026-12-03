// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../src/arch/x86_64/cpu_random/read.rs"]
pub mod read;

pub use read::{rdrand_u64, rdseed_u64};
