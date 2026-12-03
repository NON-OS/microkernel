// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../src/arch/x86_64/cpu_random/detect.rs"]
pub mod detect;

pub use detect::{has_rdrand, has_rdseed};
