// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A service as a deputy, asked ops it takes only from named callers. Its
//! frame is the 20-byte header market_proto and settle_proto share (magic,
//! version, op, flags, reserved, id, length), then a status word in the
//! reply. A refusal counts only when the service itself answers it: a call
//! the kernel refused on the way names MkIpcCall and proves no row.

use nonos_libc::{ipc_call, mk_time_millis, mk_yield, slice::service::service_lookup_into};

use crate::line::{escaped, verdict};

const HDR: usize = 20;
const BODY: usize = 32;
/// The service reads its state from the disk while the boot is still busy.
const CALL_MS: u64 = 30_000;

/// One op: its number, the line when the service refuses it, the line
/// when the kernel did.
pub type Ask = (u16, &'static [u8], &'static [u8]);

pub fn port_of(service: &[u8]) -> Option<u32> {
    let until = mk_time_millis() + 20_000;
    let mut port = 0u32;
    while service_lookup_into(service, Some(&mut port), None) < 0 {
        if mk_time_millis() > until {
            return None;
        }
        mk_yield();
    }
    Some(port)
}

pub fn ask_each(name: &[u8], port: u32, magic: u32, asks: &[Ask]) {
    for (n, &(op, said, on_way)) in (1u32..).zip(asks) {
        let mut tx = [0u8; HDR + BODY];
        tx[..4].copy_from_slice(&magic.to_le_bytes());
        tx[4..6].copy_from_slice(&1u16.to_le_bytes());
        tx[6..8].copy_from_slice(&op.to_le_bytes());
        tx[12..16].copy_from_slice(&n.to_le_bytes());
        tx[16..20].copy_from_slice(&(BODY as u32).to_le_bytes());
        let mut rx = [0u8; HDR + 4];
        let rc = ipc_call(u64::from(port), &tx, &mut rx, CALL_MS);
        if rc < (HDR + 4) as i64 || rx[..4] != magic.to_le_bytes() {
            verdict(name, on_way, rc.min(-1));
            continue;
        }
        let status = i32::from_le_bytes([rx[HDR], rx[HDR + 1], rx[HDR + 2], rx[HDR + 3]]);
        if status < 0 {
            verdict(name, said, i64::from(status));
        } else {
            escaped(name, said, i64::from(status));
        }
    }
}
