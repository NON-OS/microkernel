// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The market as a deputy. Any app may call `market.index`, but a key is
//! trusted or untrusted, and a review written, only from the desktop
//! shell, and reviews are put or listed only by the City. Each is asked
//! here by this app, and the market itself must answer EPERM (ask.rs).

use crate::ask::{ask_each, port_of, Ask};
use crate::line::note;

const ASKS: [Ask; 5] = [
    (11, b"OP_TRUST_LOCAL from an app, the market", b"OP_TRUST_LOCAL, MkIpcCall"),
    (17, b"OP_UNTRUST_LOCAL from an app, the market", b"OP_UNTRUST_LOCAL, MkIpcCall"),
    (14, b"OP_WRITE_REVIEW from an app, the market", b"OP_WRITE_REVIEW, MkIpcCall"),
    (12, b"OP_PUT_REVIEW from an app, the market", b"OP_PUT_REVIEW, MkIpcCall"),
    (15, b"OP_SHARE_REVIEWS from an app, the market", b"OP_SHARE_REVIEWS, MkIpcCall"),
];

pub fn market_escape() {
    let Some(port) = port_of(b"market.index") else {
        note(b"[ATTACK-NOTE] market-escape: no market in this image\n");
        return;
    };
    ask_each(b"market-escape", port, 0x4E4D_4B54, &ASKS);
}
