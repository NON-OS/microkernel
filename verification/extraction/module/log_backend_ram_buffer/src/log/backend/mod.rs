// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../src/log/backend/ram_buffer.rs"]
pub mod ram_buffer;

#[path = "../../../../../../../src/log/backend/traits.rs"]
pub mod traits;

pub use ram_buffer::{RamBufferBackend, RAM_BUF_SIZE};
pub use traits::LogBackend;
