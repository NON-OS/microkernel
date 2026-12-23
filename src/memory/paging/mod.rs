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
#[cfg(feature = "nonos-ro-page-tables")]
pub mod table_copy;
pub mod table_frames;
pub mod table_grow;
#[cfg(feature = "nonos-ro-page-tables")]
pub mod table_guard;
#[cfg(feature = "nonos-ro-page-tables")]
mod table_pool;
#[cfg(all(feature = "nonos-ro-page-tables", target_arch = "x86_64"))]
pub mod table_takeover;
pub mod table_window;
pub mod tlb;
pub mod types;

pub use constants::*;
pub use error::{PageFaultInfo, PagingError, PagingResult};
pub use manager::*;
pub use types::{PageMapping, PagePermissions, PageSize, PagingStats};
