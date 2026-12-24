// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules of the ANS, mounted by path beside those they use.

#[path = "../../../../src/arch/aarch64/apple/ans_buffer.rs"]
pub mod ans_buffer;
#[path = "../../../../src/arch/aarch64/apple/ans_command.rs"]
pub mod ans_command;
#[path = "../../../../src/arch/aarch64/apple/ans_namespace.rs"]
pub mod ans_namespace;
#[path = "../../../../src/arch/aarch64/apple/ans_read.rs"]
pub mod ans_read;
