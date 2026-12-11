// NONOS Operating System (AGPL-3.0-or-later)
//! The file of the kernel for the two device windows of the broker.

#[path = "../../../../../src/hardware/broker/windows.rs"]
mod windows;

pub use windows::touches_device_window;
