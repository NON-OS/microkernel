/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors (AGPL-3.0-or-later)
 */

//! The hardware RF-kill switch, as the Intel driver's status reply says it:
//! bit 0 of the word after the stage, step and detail word
//! (capsule_driver_iwlwifi server/control/kinds.rs, FLAG_RF_KILL). The
//! other drivers do not report a switch, and say nothing of one. Pure, so
//! the panel proofs hold it; `Driver::radio_switch_off` asks (stage.rs).

/// Where the flags word starts in the status body: stage, step, detail.
pub const FLAGS_AT: usize = 1 + 1 + 4;
/// The switch has the radio off.
pub const FLAG_RF_KILL: u32 = 1;

/// Whether a status body says the radio switch has the radio off. A body
/// too short to carry the word says nothing.
pub fn switch_off(status: &[u8]) -> bool {
    status
        .get(FLAGS_AT..FLAGS_AT + 4)
        .is_some_and(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]]) & FLAG_RF_KILL != 0)
}
