// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../../src/arch/x86_64/syscall/manager/init.rs"]
pub mod init;

#[path = "../../../../../../../../../src/arch/x86_64/syscall/manager/program.rs"]
pub mod program;

pub use init::{init, init_ap};
