// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/broker/pio/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/hardware/broker/pio/grant.rs"]
pub mod grant;

#[path = "../../../../../../../../src/hardware/broker/pio/types.rs"]
pub mod types;

#[path = "../../../../../../../../src/hardware/broker/pio/width.rs"]
pub mod width;

pub use types::{PioError, PioGrantRequest, PioGrantResult, PioWidth};
