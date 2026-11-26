// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../src/memory/page_allocator/constants.rs"]
pub mod constants;

pub mod error;

pub mod manager;

pub mod types;

pub use error::{PageAllocError, PageAllocResult};
pub use manager::*;
pub use types::{PageInfo};
