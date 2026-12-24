/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors (AGPL-3.0-or-later)
 */

//! The Wi-Fi driver, whichever one this machine runs, and the control
//! protocol it answers.

mod ap_words;
mod call;
mod connect;
mod find;
mod firmware_switch;
mod fw_step;
mod intel_step;
mod join_text;
mod link;
mod reply;
mod rf_kill;
mod scan;
mod send;
mod services;
mod stage;
mod stage_kind;
mod stop;
mod stop_words;

pub use crate::join_wire::{ConnectResult, Link};
pub use ap_words::said_text;
pub use call::OP_STATUS;
pub use find::{find, Driver};
pub use firmware_switch::{
    firmware_switch, firmware_switch_off, FirmwareSwitch, KIND_DELL, KIND_THINKPAD, REPLY_LEN,
};
pub use fw_step::firmware_step_text;
pub use join_text::join_text;
pub use reply::WIFI_HDR;
pub use rf_kill::{switch_off, FLAG_RF_KILL};
pub use scan::{ScanOutcome, ScanStats};
pub use stage_kind::DriverStage;
pub use stop::StopWhy;
