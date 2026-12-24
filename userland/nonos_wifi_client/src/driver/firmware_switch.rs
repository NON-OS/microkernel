/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors (AGPL-3.0-or-later)
 */

//! The radio switch as a laptop's firmware reports it, for the cards whose
//! driver cannot read one (all but the Intel driver, rf_kill.rs). Two
//! sources, each read by evaluating one ACPI method and decoded here:
//!
//! - Dell's radio button device (_HID DELRBTN or DELLABCE): CRBT says
//!   which kind it is, 0 or 1 a slide switch, 2 or 3 a button that holds
//!   no position; GRBT reads the switch, 0 when it has the radios off.
//! - The ThinkPad hotkey device (_HID LEN0068 or IBM0068): WLSW reads the
//!   switch, bit 0 clear when it has the radios off.
//!
//! The ACPI capsule evaluates the method; this file only says what the
//! numbers mean. Pure, so the panel proofs hold it over synthetic values.

/// A firmware switch source and the values its methods returned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FirmwareSwitch {
    /// Dell's radio button device: CRBT's kind, GRBT's reading.
    Dell { kind: u64, reading: u64 },
    /// The ThinkPad hotkey device: WLSW's reading.
    ThinkPad { reading: u64 },
}

/// Reply kind bytes, in the order the sources are listed above.
pub const KIND_DELL: u8 = 1;
pub const KIND_THINKPAD: u8 = 2;
/// Reply: kind byte, seven bytes kept zero, then two little-endian words.
pub const REPLY_LEN: usize = 8 + 8 + 8;

/// The source a reply names, if it is whole and its kind is known.
pub fn firmware_switch(reply: &[u8]) -> Option<FirmwareSwitch> {
    let word = |at: usize| -> Option<u64> {
        let b = reply.get(at..at + 8)?;
        Some(u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]))
    };
    let (a, b) = (word(8)?, word(16)?);
    match *reply.first()? {
        KIND_DELL => Some(FirmwareSwitch::Dell { kind: a, reading: b }),
        KIND_THINKPAD => Some(FirmwareSwitch::ThinkPad { reading: a }),
        _ => None,
    }
}

/// Whether the switch has the radio off: `None` when the source holds no
/// position (a button) and so says nothing either way.
pub fn firmware_switch_off(s: FirmwareSwitch) -> Option<bool> {
    match s {
        FirmwareSwitch::Dell { kind: 0 | 1, reading } => Some(reading == 0),
        FirmwareSwitch::Dell { .. } => None,
        FirmwareSwitch::ThinkPad { reading } => Some(reading & 1 == 0),
    }
}
