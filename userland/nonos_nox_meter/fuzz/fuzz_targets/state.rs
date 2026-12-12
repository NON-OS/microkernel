// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Any bytes as each record the meter keeps: the state file, the order
//! table, the owned table, one order, one owned row and a kept escrow
//! offer. Each reader refuses or reads, never panics, and what it reads
//! writes back to the very bytes it came from, so no two files read as one.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_nox_meter::buy::{decode_owned, encode_owned, Owned};
use nonos_nox_meter::escrow::KeptOffer;
use nonos_nox_meter::orders::{decode_orders, encode_orders, Order};
use nonos_nox_meter::persist::{decode, encode};

fuzz_target!(|b: &[u8]| {
    if let Ok(s) = decode(b) {
        assert_eq!(encode(&s).as_deref(), Some(b), "state");
    }
    if let Some(all) = decode_orders(b) {
        assert_eq!(encode_orders(&all).as_deref(), Some(b), "orders");
    }
    if let Some(all) = decode_owned(b) {
        assert_eq!(encode_owned(&all).as_deref(), Some(b), "owned");
    }
    if let Some(o) = Order::decode(b) {
        let mut out = Vec::new();
        o.encode(&mut out);
        assert_eq!(out, b, "order");
    }
    if let Some(o) = Owned::decode(b) {
        let mut out = Vec::new();
        o.encode(&mut out);
        assert_eq!(out, b, "owned row");
    }
    if let Some(k) = KeptOffer::decode(b) {
        assert_eq!(k.encode(), b, "kept offer");
    }
});
