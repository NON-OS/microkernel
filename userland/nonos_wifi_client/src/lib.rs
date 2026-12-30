/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors (AGPL-3.0-or-later)
 */

//! The Wi-Fi client Settings, first-boot setup and net_core share.
//!
//! `driver` finds whichever Wi-Fi driver service is registered and speaks the
//! control protocol both drivers answer: status, scan, join, link and leave.
//! `saved` keeps the networks a person chose to remember, sealed with
//! ChaCha20-Poly1305 under a key the TPM derives for this machine and boot
//! state, in a fixed-size record in the NONOS store. `network` and `wire` are
//! the scan result and its wire format; `join_wire` the join and link
//! messages, with the flags that keep a network saved as WPA3 off WPA2.

#![no_std]

extern crate alloc;

mod driver;
mod join_wire;
mod network;
mod saved;
mod shown;
mod wipe;
mod wire;

pub use driver::{
    find, firmware_step_text, firmware_switch, firmware_switch_off, join_text, said_text,
    switch_off, ConnectResult, Driver, DriverStage, FirmwareSwitch, Link, ScanOutcome, ScanStats,
    StopWhy, FLAG_RF_KILL, KIND_DELL, KIND_THINKPAD, OP_STATUS, REPLY_LEN, WIFI_HDR,
};
pub use join_wire::{parse_link, JoinFlags, LastJoin, LinkEnded, AKM_SAE};
pub use network::{ScanNetwork, SSID_MAX};
pub use saved::{
    bound_store_calls, forget, forget_all, keeps_state, load, pin_wpa3, remember, remember_with,
    saved_flags, sealing_ready, Dropped, SavedError, SavedFlags, SavedList, PASS_MAX,
    SAVED_UNREADABLE, SLOTS,
};
pub use shown::ShownName;
pub use wipe::wipe;
pub use wire::parse_scan;
