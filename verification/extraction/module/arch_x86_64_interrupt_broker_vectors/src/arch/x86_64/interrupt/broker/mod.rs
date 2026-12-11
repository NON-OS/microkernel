// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/interrupt/broker/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/x86_64/interrupt/broker/vectors.rs"]
pub mod vectors;

pub use vectors::{slot_of, vector_of, BROKER_VEC_COUNT, BROKER_VEC_MAX, BROKER_VEC_MIN};
