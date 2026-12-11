// NONOS Operating System (AGPL-3.0-or-later)
//! The channels the RTL8852BE tunes (NKA-2026-113): over every number on
//! both bands, a channel is taken exactly when it is 1 to 14 or a real
//! 20 MHz 5 GHz channel, every channel taken has its own row of power
//! limits inside the table, and no two share one; and the softmac join
//! takes the channel of a beacon only as the world table and the channel it
//! was heard on allow.

use crate::chan::Chan;
use crate::phy::txpwr::{ch_index, BYRATE_WORDS, CH_WORDS, TXPWR};

const VISIT: &str = include_str!("../../../nonos_wifi_core/src/softmac/join/visit.rs");

fn real(five: bool, ch: u8) -> bool {
    match five {
        false => (1..=14).contains(&ch),
        true => [36, 40, 44, 48, 52, 56, 60, 64, 100, 104, 108, 112, 116, 120, 124, 128, 132, 136, 140, 144]
            .contains(&ch)
            || [149, 153, 157, 161, 165, 169, 173, 177].contains(&ch),
    }
}

#[test]
fn every_number_is_taken_exactly_when_it_is_a_real_channel() {
    let words = TXPWR.len() / 4;
    let mut rows = std::collections::BTreeSet::new();
    for five in [false, true] {
        for ch in 0..=u8::MAX {
            let c = Chan::new(five, ch);
            assert_eq!(c.is_some(), real(five, ch), "five {five} ch {ch}");
            let Some(c) = c else { continue };
            let i = ch_index(c).expect("a row for every channel taken");
            assert!(2 * BYRATE_WORDS + 2 + (i + 1) * CH_WORDS <= words, "ch {ch}: row {i} past the table");
            assert!(rows.insert(i), "ch {ch}: row {i} twice");
        }
    }
}

#[test]
fn the_join_asks_the_world_table_for_a_beacons_channel() {
    assert!(VISIT.contains("channel: named.and_then(|n| join_channel(channel, n)).unwrap_or(channel),"));
    assert!(!VISIT.contains("channel: named.unwrap_or(channel),"));
}
