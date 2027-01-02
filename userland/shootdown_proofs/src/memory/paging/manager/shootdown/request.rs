// NONOS Operating System (AGPL-3.0-or-later)
//! The request of the round in progress, as the kernel keeps it.

use std::sync::atomic::{AtomicU32, AtomicU64};

pub static REQ_VA: AtomicU64 = AtomicU64::new(0);
pub static REQ_PAGES: AtomicU32 = AtomicU32::new(0);
pub static REQ_PENDING_ACKS: AtomicU32 = AtomicU32::new(0);
