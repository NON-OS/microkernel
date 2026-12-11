// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/syscall/` this crate reaches, each included by #[path].

pub mod abi;

pub mod dispatch;

pub mod numbers;

pub use numbers::SyscallNumber;
