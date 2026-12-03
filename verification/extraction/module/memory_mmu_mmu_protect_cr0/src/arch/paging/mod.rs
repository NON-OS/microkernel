// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../src/arch/paging/write_protect.rs"]
pub mod write_protect;

pub use write_protect::{disable_write_protection, enable_write_protection};
