// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../src/arch/x86_64/cpu_random/detect.rs"]
pub mod detect;

#[path = "../../../../../../../../src/arch/x86_64/cpu_random/read.rs"]
pub mod read;

pub use detect::{has_rdrand, has_rdseed};
pub use read::{rdrand_u64, rdseed_u64};
