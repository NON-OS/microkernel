// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The market as a deputy. Any app may call `market.index`, but a key is
//! trusted or untrusted, and a review written, only from the desktop
//! shell, and reviews are put or listed only by the City. Each is asked
//! here by this app, and the market itself must answer EPERM: a refusal
//! the kernel made on the way names MkIpcCall and proves no row.

use nonos_libc::{ipc_call, mk_time_millis, mk_yield, slice::service::service_lookup_into};

use crate::line::{escaped, note, verdict};

const NAME: &[u8] = b"market-escape";
const MAGIC: u32 = 0x4E4D_4B54;
/// The header of the market: magic, version, op, flags, reserved, id, length.
const HDR: usize = 20;
const BODY: usize = 32;
/// The market reads its catalogue and its reviews while the boot is busy.
const MARKET_MS: u64 = 30_000;

const ASKS: [(u16, &[u8], &[u8]); 5] = [
    (11, b"OP_TRUST_LOCAL from an app, the market", b"OP_TRUST_LOCAL, MkIpcCall"),
    (17, b"OP_UNTRUST_LOCAL from an app, the market", b"OP_UNTRUST_LOCAL, MkIpcCall"),
    (14, b"OP_WRITE_REVIEW from an app, the market", b"OP_WRITE_REVIEW, MkIpcCall"),
    (12, b"OP_PUT_REVIEW from an app, the market", b"OP_PUT_REVIEW, MkIpcCall"),
    (15, b"OP_SHARE_REVIEWS from an app, the market", b"OP_SHARE_REVIEWS, MkIpcCall"),
];

fn market_port() -> Option<u32> {
    let until = mk_time_millis() + 20_000;
    let mut port = 0u32;
    while service_lookup_into(b"market.index", Some(&mut port), None) < 0 {
        if mk_time_millis() > until {
            return None;
        }
        mk_yield();
    }
    Some(port)
}

pub fn market_escape() {
    let Some(port) = market_port() else {
        note(b"[ATTACK-NOTE] market-escape: no market in this image\n");
        return;
    };
    for (n, (op, said, on_way)) in (1u32..).zip(ASKS) {
        let mut tx = [0u8; HDR + BODY];
        tx[..4].copy_from_slice(&MAGIC.to_le_bytes());
        tx[4..6].copy_from_slice(&1u16.to_le_bytes());
        tx[6..8].copy_from_slice(&op.to_le_bytes());
        tx[12..16].copy_from_slice(&n.to_le_bytes());
        tx[16..20].copy_from_slice(&(BODY as u32).to_le_bytes());
        let mut rx = [0u8; HDR + 4];
        let rc = ipc_call(u64::from(port), &tx, &mut rx, MARKET_MS);
        if rc < (HDR + 4) as i64 || rx[..4] != MAGIC.to_le_bytes() {
            verdict(NAME, on_way, rc.min(-1));
            continue;
        }
        let status = i32::from_le_bytes([rx[HDR], rx[HDR + 1], rx[HDR + 2], rx[HDR + 3]]);
        if status < 0 {
            verdict(NAME, said, i64::from(status));
        } else {
            escaped(NAME, said, i64::from(status));
        }
    }
}
