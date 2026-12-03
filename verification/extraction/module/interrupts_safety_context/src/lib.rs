// NONOS Operating System (AGPL-3.0-or-later)
//! Extraction root for `src/interrupts/safety/context.rs`: the module and the modules it refers to,
//! each included from the kernel by #[path].

#![no_std]
#![allow(dead_code, unused_imports, unused_variables, unreachable_code)]

extern crate alloc;

pub mod arch;

pub mod interrupts;

pub mod smp;
