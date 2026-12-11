// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/aarch64/fpu/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/arch/aarch64/fpu/context.rs"]
pub mod context;

#[path = "../../../../../../../../src/arch/aarch64/fpu/slot.rs"]
pub mod slot;

#[path = "../../../../../../../../src/arch/aarch64/fpu/sme_layout.rs"]
pub mod sme_layout;

#[path = "../../../../../../../../src/arch/aarch64/fpu/sme_slot.rs"]
pub mod sme_slot;

pub use context::FpSimdContext;
pub use slot::FpSimdSlot;
