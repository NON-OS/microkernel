/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors (AGPL-3.0-or-later)
 */

//! What the access point itself said when a join failed, in a line a panel
//! can show in place of `join_text`'s.
//!
//! A refusal (-5) carries the access point's status code, and a network
//! that dropped the computer mid-handshake (-6) its reason code, both from
//! IEEE 802.11 (`ConnectResult::ap_code`). Only codes a person can act on
//! are worded; the rest, and a zero, leave `join_text`'s line. Pure, so the
//! panel proofs hold it.

/// The join was refused by the access point (`join_text` -5).
const REFUSED: i32 = -5;
/// The access point dropped the computer before the join finished (-6).
const DROPPED: i32 = -6;

/// The access point's own reason for a failed join, if it gave one worth
/// telling: `code` is the join's status, `ap_code` the access point's.
pub fn ap_text(code: i32, ap_code: u16) -> Option<&'static str> {
    match (code, ap_code) {
        (REFUSED, 10) => Some("The access point refused: it needs something this card cannot do"),
        (REFUSED, 12) => Some("The access point refused this computer; check its allowed devices"),
        (REFUSED, 13) => Some("The access point does not accept this way of signing in"),
        (REFUSED, 17) => Some("The access point is full; try again when a device leaves"),
        (REFUSED, 18) => Some("The access point needs speeds this card does not offer"),
        (REFUSED, 30) => Some("The access point asked to wait; try again in a moment"),
        (REFUSED, 31) => Some("The access point refused: its protected-frames rule differs"),
        (REFUSED, 40..=46) => Some("The access point refused the security this computer offered"),
        (REFUSED, 77) => Some("WPA3: the access point uses a group this computer lacks"),
        (DROPPED, 2) => Some("The access point no longer accepted this computer; join again"),
        (DROPPED, 3) => Some("The access point left the network during the join"),
        (DROPPED, 4) => Some("The access point dropped this computer as idle; join again"),
        (DROPPED, 5) => Some("The access point is full; try again when a device leaves"),
        (DROPPED, 14 | 15) => Some("The handshake failed; check the passphrase"),
        (DROPPED, 16) => Some("The access point stopped sharing its group key; join again"),
        (DROPPED, 23) => Some("The network asks for a sign-in NONOS does not support"),
        _ => None,
    }
}
