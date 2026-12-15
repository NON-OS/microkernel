// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Settle as a deputy. Every op it serves reaches an RPC host, so each is
//! taken only from the names settle_proto callers.rs lists: a transaction
//! sent only for payment or a wallet, the chain read, a purchase settled,
//! an escrow fetched and a delivery read only for theirs. This app is none
//! of them, and settle itself must answer EPERM to each (ask.rs).

use crate::ask::{ask_each, port_of, Ask};
use crate::line::note;

const ASKS: [Ask; 5] = [
    (2, b"OP_BROADCAST from an app, settle", b"OP_BROADCAST, MkIpcCall"),
    (7, b"OP_READ from an app, settle", b"OP_READ, MkIpcCall"),
    (10, b"OP_SETTLE from an app, settle", b"OP_SETTLE, MkIpcCall"),
    (9, b"OP_FETCH from an app, settle", b"OP_FETCH, MkIpcCall"),
    (12, b"OP_DELIVERED from an app, settle", b"OP_DELIVERED, MkIpcCall"),
];

pub fn settle_escape() {
    let Some(port) = port_of(b"nox_settle") else {
        note(b"[ATTACK-NOTE] settle-escape: no settle in this image\n");
        return;
    };
    ask_each(b"settle-escape", port, 0x4C54_534E, &ASKS);
}
