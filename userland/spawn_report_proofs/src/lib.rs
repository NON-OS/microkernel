// NONOS Operating System (AGPL-3.0-or-later)
//! Host proofs for init's last spawn line. The failure count, the report and
//! the spawn error are the kernel's own files; the console is a stand-in that
//! keeps what was written.

#![cfg(test)]

extern crate alloc;

pub mod console;
pub mod stages;

#[path = "../../../src/userspace/init/capsule_boot/failures.rs"]
mod failures;
#[path = "../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/error.rs"]
mod load_error;
#[path = "../../../src/kernel_core/process_spawn/capsule_spawn/spawn_error.rs"]
mod spawn_error;
#[path = "../../../src/userspace/init/spawn_report.rs"]
mod spawn_report;
#[path = "../../../src/process/core/start_env.rs"]
pub mod start_env;
/// The two spawn calls' errno maps, the kernel's own, under the paths they
/// name their errnos by.
#[path = "../../../src/syscall/microkernel"]
pub mod microkernel {
    pub mod errnos;
    pub mod proc_spawn {
        use crate::kernel_core::process_spawn::capsule_spawn::LoadError;
        mod errno;
        /// What MkProcSpawn answers `e`.
        pub(crate) fn spawn_errno(e: LoadError) -> i64 {
            errno::errno(e)
        }
    }
    pub mod capsule_load {
        use crate::kernel_core::process_spawn::capsule_spawn::LoadError;
        mod errno;
        /// What the capsule load answers `e`.
        pub(crate) fn load_errno(e: LoadError) -> i64 {
            errno::load_errno(e)
        }
    }
}

pub(crate) mod syscall {
    pub(crate) use crate::microkernel;
}

pub(crate) mod process {
    pub(crate) mod core {
        pub(crate) use crate::start_env;
    }
}

pub mod kernel_core {
    pub mod process_spawn {
        pub mod capsule_spawn {
            pub use crate::load_error::LoadError;
            pub use crate::spawn_error::SpawnError;
        }
    }
}

pub mod security {
    pub mod capsule_manifest {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum ManifestVerifyError {
            PayloadHash,
        }
    }
    pub mod nonos_id_cert {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum IdCertVerifyError {
            TrustAnchorPolicy,
        }
    }
}

pub mod sys {
    pub use crate::console::{boot_log, serial};
    pub use crate::stages::{bringup, clock};
}

pub mod hardware {
    pub use crate::stages::boot_census;
}

/// What `super::capsule_boot` names from the report, which sits at the root here.
mod capsule_boot {
    pub(crate) use crate::failures::failed;
}

#[cfg(test)]
mod count_tests;
#[cfg(test)]
mod errno_tests;
#[cfg(test)]
mod source;
#[cfg(test)]
mod source_tests;
