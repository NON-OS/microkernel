// NONOS Operating System (AGPL-3.0-or-later)
//! The bounds: a header naming a body no transfer carries is no report,
//! refused before a frame is made for it; and a device that never comes
//! up is tried often for BRING_UP_TRIES, then less often, never given up.

use nonos_spi_hid::{header, BODY_MAX, FRAME_HEAD, HEADER_SYNC, TRANSFER_MAX};

use crate::retry::{rest_ms, Tries, BRING_UP_TRIES, RETRY_MAX_MS, RETRY_MS};

const RUN: &str = include_str!("../../capsule_driver_spi_hid/src/run.rs");
const WIRE: &str = include_str!("../../capsule_driver_spi_hid/src/spi/wire.rs");

fn hdr(words: u32) -> [u8; 4] {
    (3 | words << 8 | 1 << 22 | (HEADER_SYNC as u32) << 24).to_le_bytes()
}

#[test]
fn a_body_longer_than_a_transfer_is_no_report() {
    assert_eq!((TRANSFER_MAX, BODY_MAX + FRAME_HEAD), (4000, 4000));
    assert!(WIRE.contains("pub const TRANSFER_MAX: usize = 4000;"), "spi0's bound");
    let fits = (BODY_MAX / 4) as u32;
    assert_eq!(header(hdr(fits)).map(|h| h.body_len), Some(BODY_MAX));
    assert_eq!(header(hdr(fits + 1)), None, "a word past the transfer");
    assert_eq!(header(hdr(0x3FFF)), None, "the field's most, 64 KiB");
}

#[test]
fn a_device_that_never_answers_is_asked_less_often_and_never_given_up() {
    let mut t = Tries::default();
    for _ in 1..BRING_UP_TRIES {
        assert_eq!(t.failed(), RETRY_MS, "half a second apart at first");
        assert!(!t.slowed());
    }
    assert_eq!(t.failed(), 1_000);
    assert!(t.slowed(), "said once, as the tries slow down");
    assert_eq!(t.failed(), 2_000);
    assert!(!t.slowed());
    assert_eq!(BRING_UP_TRIES, 20, "ten seconds at 500 ms");
    assert_eq!(rest_ms(u32::MAX), RETRY_MAX_MS);
    let (mut spent, mut tries) = (0u64, 0u32);
    while spent < 3_600_000 {
        tries += 1;
        spent += rest_ms(tries);
    }
    assert!(tries < 100, "{tries} tries in the first hour");
    let at = |s: &str| RUN.find(s).unwrap_or_else(|| panic!("{s} not in run.rs"));
    assert!(!RUN.contains("mk_exit"), "the loop never leaves");
    assert!(at("let rest = tries.failed();") < at("let _ = mk_idle_ms(rest);"));
    assert!(at("let _ = mk_idle_ms(rest);") < at("\n            tries = Tries::default();"));
}
