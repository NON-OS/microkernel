// NONOS Operating System (AGPL-3.0-or-later)
//! TCR values for the EL2 and VHE layouts, PS or IPS capped at 48 bits, and
//! the MAIR value.

use super::*;

#[test]
fn tcr_takes_the_layout_e2h_selects() {
    // An the PARange of M5 is 42 bits (2); a 48-bit-capable core 5; more is capped.
    let el2 = tcr(false, 2);
    assert_eq!(el2 & 0x3f, 16, "T0SZ");
    assert_eq!((el2 >> 16) & 0b111, 2, "PS");
    assert_ne!(el2 & (1 << 31), 0, "RES1");
    assert_ne!(el2 & (1 << 23), 0, "RES1");
    assert_eq!((el2 >> 32) & 0b111, 0, "nothing in the EL1 layout's IPS");
    let vhe = tcr(true, 2);
    assert_eq!(vhe & 0x3f, 16, "T0SZ");
    assert_eq!((vhe >> 32) & 0b111, 2, "IPS");
    assert_ne!(vhe & (1 << 23), 0, "EPD1: TTBR1 never walked");
    assert_eq!((vhe >> 30) & 0b11, 0b10, "TG1 a valid 4 KiB encoding");
    assert_eq!((vhe >> 16) & 0x3f, 0, "nothing in T1SZ");
    for t in [el2, vhe] {
        assert_eq!((t >> 8) & 0b1111, 0b0101, "write-back walks");
        assert_eq!((t >> 12) & 0b11, 0b11, "inner shareable");
        assert_eq!((t >> 14) & 0b11, 0, "4 KiB granule");
    }
    assert_eq!((tcr(true, 7) >> 32) & 0b111, 5, "capped at 48 bits");
    assert_eq!(MAIR, 0xff00);
}
