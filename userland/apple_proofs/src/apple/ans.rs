// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules of the ANS, mounted by path beside those they use.

use super::coproc_memory_types;

#[path = "../../../../src/arch/aarch64/apple/ans_buffer.rs"]
pub mod ans_buffer;
#[path = "../../../../src/arch/aarch64/apple/ans_command.rs"]
pub mod ans_command;
#[path = "../../../../src/arch/aarch64/apple/ans_cursor.rs"]
mod ans_cursor;
#[path = "../../../../src/arch/aarch64/apple/ans_entry.rs"]
pub mod ans_entry;
#[path = "../../../../src/arch/aarch64/apple/ans_namespace.rs"]
pub mod ans_namespace;
#[path = "../../../../src/arch/aarch64/apple/ans_queue.rs"]
pub mod ans_queue;
#[path = "../../../../src/arch/aarch64/apple/ans_queue_types.rs"]
pub mod ans_queue_types;
#[path = "../../../../src/arch/aarch64/apple/ans_read.rs"]
pub mod ans_read;
#[path = "../../../../src/arch/aarch64/apple/ans_regs.rs"]
pub mod ans_regs;
#[path = "../../../../src/arch/aarch64/apple/ans_send.rs"]
pub mod ans_send;
#[path = "../../../../src/arch/aarch64/apple/ans_tags.rs"]
pub mod ans_tags;
