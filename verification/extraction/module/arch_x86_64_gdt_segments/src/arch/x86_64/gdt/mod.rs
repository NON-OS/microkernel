// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../src/arch/x86_64/gdt/constants.rs"]
pub mod constants;

#[path = "../../../../../../../../src/arch/x86_64/gdt/segments.rs"]
pub mod segments;

pub use constants::*;
pub use segments::reload_segments;
