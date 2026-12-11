// NONOS Operating System (AGPL-3.0-or-later)
#[path = "../../../../../src/arch/fdt/endian.rs"]
pub mod endian;
#[path = "../../../../../src/arch/fdt/error.rs"]
pub mod error;
#[path = "../../../../../src/arch/fdt/header.rs"]
pub mod header;
#[path = "../../../../../src/arch/fdt/layout.rs"]
pub mod layout;
#[path = "../../../../../src/arch/fdt/limits.rs"]
pub mod limits;
#[path = "../../../../../src/arch/fdt/parser.rs"]
pub mod parser;
#[path = "../../../../../src/arch/fdt/property/mod.rs"]
pub mod property;
#[path = "../../../../../src/arch/fdt/strings.rs"]
pub mod strings;
#[path = "../../../../../src/arch/fdt/tokens.rs"]
pub mod tokens;
#[path = "../../../../../src/arch/fdt/validate.rs"]
mod validate;
#[path = "../../../../../src/arch/fdt/walker/mod.rs"]
pub mod walker;

/// The `riscv,isa` string parse, and Zkr `seed` status, from the kernel.
/// parse.rs names its flags as `super::flags`, so both sit here.
#[path = "../../../../../src/arch/fdt/find/isa/flags.rs"]
pub mod flags;
#[path = "../../../../../src/arch/fdt/find/isa/parse.rs"]
pub mod isa_parse;
#[path = "../../../../../src/arch/riscv64/cpu_random/opst.rs"]
pub mod riscv_seed;
#[cfg(test)]
mod isa_seed_tests;
#[path = "../../../../../src/arch/fdt/find/plic/mod.rs"]
pub mod plic;
#[cfg(test)]
mod plic_tests;
