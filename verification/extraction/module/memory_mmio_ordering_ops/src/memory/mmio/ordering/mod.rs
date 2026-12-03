// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../src/memory/mmio/ordering/accessor.rs"]
pub mod accessor;

#[path = "../../../../../../../../src/memory/mmio/ordering/backend.rs"]
pub mod backend;

#[path = "../../../../../../../../src/memory/mmio/ordering/ops.rs"]
pub mod ops;

pub use accessor::Mmio;
