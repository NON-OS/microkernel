// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/broker/confine/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/hardware/broker/confine/member.rs"]
pub mod member;

#[path = "../../../../../../../../src/hardware/broker/confine/port_only.rs"]
pub mod port_only;
