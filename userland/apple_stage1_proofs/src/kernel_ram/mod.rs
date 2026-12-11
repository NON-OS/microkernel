// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel reader of the memory map of a loader, which takes free RAM from
//! the map the stage writes (src/arch/aarch64/boot/memory).

#[allow(dead_code)]
#[path = "../../../../src/arch/aarch64/boot/memory/usable.rs"]
pub mod usable;
#[path = "../../../../src/arch/aarch64/boot/memory/efi_runs.rs"]
pub mod efi_runs;
