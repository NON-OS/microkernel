// NONOS Operating System (AGPL-3.0-or-later)
//! An SMC whose shared buffer is out of reach: it is ready wherever the buffer
//! is, and takes only reads of four bytes or less. The keys read all are.

use crate::apple::smc::{Inbound, Smc, SmcError};
use crate::apple::smc_rounds::KEYS;
use crate::apple::smc_value::{Kind, Value};
use std::collections::HashSet;

#[test]
fn only_a_read_that_fits_the_answer_is_sent() {
    let mut s = Smc::without_buffer();
    assert_eq!(s.read_key(1, 1), Err(SmcError::NotReady));
    assert_eq!(s.inbound(0x3_0000_0000), Ok(Inbound::Unplaced));
    for (cmd, size) in [(0x10, 5), (0x11, 1), (0x13, 0), (0x20, 1)] {
        assert_eq!(s.command(cmd, size, 0, 1), Err(SmcError::NoBuffer), "{cmd:#x} {size}");
    }
    assert_eq!(s.write_key(1, 1), Err(SmcError::NoBuffer));
    assert!(s.read_key(1, 4).is_ok(), "a refused command is not out");
}

#[test]
fn every_key_fits_and_none_that_controls_the_charge_is_among_them() {
    let codes: HashSet<_> = KEYS.iter().map(|k| k.code().to_be_bytes()).collect();
    assert_eq!(codes.len(), KEYS.len(), "each its own");
    for w in [b"CHLS", b"CHWA", b"CHTE", b"CH0B", b"CH0C", b"CH0I", b"CH0J", b"CH0K", b"NTAP"] {
        assert!(!codes.contains(w));
    }
    assert!(KEYS.iter().all(|k| (1..=4).contains(&k.kind().size())));
}

#[test]
fn a_value_is_its_low_bytes_and_only_at_the_exact_size() {
    let data = 0x8001_fffe;
    let good = [
        (Kind::U8, 1, Value::U8(0xfe)),
        (Kind::Flag, 1, Value::Flag(true)),
        (Kind::U16, 2, Value::U16(0xfffe)),
        (Kind::U32, 4, Value::U32(data)),
    ];
    for (kind, size, value) in good {
        for n in 0..=9 {
            assert_eq!(kind.from_answer(n, data), (n == size).then_some(value), "{kind:?} {n}");
        }
    }
    assert_eq!(Kind::Flag.from_answer(1, 0x100), Some(Value::Flag(false)), "one byte of it");
}
