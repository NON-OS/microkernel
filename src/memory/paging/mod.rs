// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

extern crate alloc;

pub mod constants;
pub mod entry_store;
pub mod error;
pub mod manager;
mod stats;
pub mod table_book;
pub mod table_window;
pub mod tlb;
pub mod types;

pub use constants::*;
pub use error::{PageFaultInfo, PagingError, PagingResult};
pub use manager::*;
pub use types::{PageMapping, PagePermissions, PageSize, PagingStats};
