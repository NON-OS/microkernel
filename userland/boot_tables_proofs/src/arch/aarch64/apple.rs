// NONOS Operating System (AGPL-3.0-or-later)
//! The one Apple constant the table builder reads: where the SMC mailbox
//! lies in its ASC window (`src/arch/aarch64/apple/smc_window.rs`, whose
//! driver needs the kernel and is not mounted). tests/apple_devices.rs holds
//! it to the line of the kernel.

pub mod smc_window {
    pub const MAILBOX: (u64, u64) = (0x8000, 0x4000);
}
