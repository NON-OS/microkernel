// NONOS Operating System (AGPL-3.0-or-later)
//! Host proofs for the secondaries that take processes. What `arch` and `smp`
//! mount are the kernel's own files.

pub mod arch;
pub mod machine;
/// The stop of a CPU serves a last shootdown; no core here is ever stopped.
pub mod memory {
    pub mod paging {
        pub mod manager {
            pub fn handle_shootdown_ipi() {}
        }
    }
}
pub mod process;
pub mod smp;
pub mod sys;

#[cfg(test)]
mod loop_tests;
#[cfg(test)]
mod race_tests;
#[cfg(test)]
mod record_tests;
