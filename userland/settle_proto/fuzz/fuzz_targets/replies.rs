// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Any bytes as each body settle reads or answers: the wallet, the meter,
//! the store and the installer read the replies, settle the requests. Each
//! reader refuses or reads, never panics, and what it reads writes back to
//! the very bytes it came from, so no two byte strings read as one.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_settle_proto::*;

macro_rules! same {
    ($ty:ty, $b:expr) => {
        if let Some(v) = <$ty>::parse($b) {
            let again = v.encode();
            assert_eq!(AsRef::<[u8]>::as_ref(&again), $b, stringify!($ty));
        }
    };
}

macro_rules! same_opt {
    ($ty:ty, $b:expr) => {
        if let Some(v) = <$ty>::parse($b) {
            assert_eq!(v.encode().as_deref(), Some($b), stringify!($ty));
        }
    };
}

fn words(b: &[u8]) {
    if let Some(ret) = parse_read_reply(b) {
        assert_eq!(read_reply(&ret).as_deref(), Some(b), "read reply");
    }
    if let Some(ch) = parse_chain_hash(b) {
        assert_eq!(&chain_hash(ch.chain_id, &ch.id)[..], b, "chain hash");
    }
    if let Some((id, rest)) = b.split_first_chunk::<32>() {
        if let Some(rows) = parse_listing_reply(rest, id) {
            assert_eq!(listing_reply(&rows).as_deref(), Some(rest), "listing reply");
        }
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((&pick, b)) = data.split_first() else { return };
    match pick % 13 {
        0 => same!(ChannelState, b),
        1 => same!(Gas, b),
        2 => same!(Head, b),
        3 => same!(Opened, b),
        4 => same!(Purchased, b),
        5 => same!(Quote, b),
        6 => same!(Page, b),
        7 => same_opt!(Intent, b),
        8 => same_opt!(Read, b),
        9 => same_opt!(Settled, b),
        // An escrow FETCH is read whole here, its form byte first.
        10 => same_opt!(Fetch, b),
        _ => words(b),
    }
});
