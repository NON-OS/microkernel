// NONOS Operating System (AGPL-3.0-or-later)
//! The hardware radio switch in the Intel driver's status reply: bit 0 of
//! the word after the stage, step and detail word, read as off only when
//! set, and the driver writing it where the client reads it.

use crate::rf_kill::{switch_off, FLAGS_AT, FLAG_RF_KILL};

fn body(flags: u32) -> Vec<u8> {
    let mut b = vec![0u8, 0];
    b.extend_from_slice(&0x30u32.to_le_bytes());
    b.extend_from_slice(&flags.to_le_bytes());
    b
}

#[test]
fn the_switch_is_off_only_when_the_flag_is_set() {
    assert!(switch_off(&body(FLAG_RF_KILL)));
    assert!(switch_off(&body(FLAG_RF_KILL | 0x80)));
    assert!(!switch_off(&body(0)));
    assert!(!switch_off(&body(0x2)), "another flag is not the switch");
    assert!(!switch_off(&body(FLAG_RF_KILL)[..FLAGS_AT + 3]), "a short reply says nothing");
    assert!(!switch_off(&[]));
}

#[test]
fn the_driver_writes_the_flag_where_the_client_reads_it() {
    let kinds = include_str!("../../capsule_driver_iwlwifi/src/server/control/kinds.rs");
    assert!(kinds.contains("pub const FLAG_RF_KILL: u32 = 1;"));
    assert_eq!(FLAG_RF_KILL, 1);
    let answer = include_str!("../../capsule_driver_iwlwifi/src/server/control/answer.rs");
    // Stage and step bytes, then the words from WIFI_HDR + 2: detail, flags.
    assert!(answer.contains("let words = [view.detail, view.flags, 0,"));
    assert!(answer.contains("put32(out, WIFI_HDR + 2 + 4 * i, *w);"));
    assert_eq!(FLAGS_AT, 2 + 4);
}
