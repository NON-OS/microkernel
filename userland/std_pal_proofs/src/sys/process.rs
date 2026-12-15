// NONOS Operating System (AGPL-3.0-or-later)
//! The process modules of std the start of a program reads, siblings as
//! in sys/process/nonos, and start_tests.rs among them, where what they
//! keep to one another is seen.

#[path = "../../../../toolchain/nonos-std/sys/process/nonos/calls.rs"]
pub mod calls;
#[cfg(test)]
mod calls_tests;
#[path = "../../../../toolchain/nonos-std/sys/process/nonos/form.rs"]
pub mod form;
#[cfg(test)]
mod prog_dir;
#[path = "../../../../toolchain/nonos-std/sys/process/nonos/program.rs"]
pub mod program;
#[cfg(test)]
mod program_tests;
#[path = "../../../../toolchain/nonos-std/sys/process/nonos/refusal.rs"]
pub mod refusal;
#[path = "../../../../toolchain/nonos-std/sys/process/nonos/request.rs"]
pub mod request;
#[cfg(test)]
mod request_tests;
#[path = "../../../../toolchain/nonos-std/sys/process/nonos/search.rs"]
pub mod search;
#[cfg(test)]
mod start_tests;
