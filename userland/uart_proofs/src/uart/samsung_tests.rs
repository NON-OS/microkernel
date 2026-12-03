// NONOS Operating System (AGPL-3.0-or-later)
//! Apple's Samsung-style console: the transmit and receive decisions read
//! only their own UTRSTAT bit, at every value of the others, and the device
//! tree's "apple,s5l-uart" names the Samsung kind while every name before it
//! keeps its own.

use super::compatible::{kind, NEEDLES};
use super::kind::UartKind;
use super::samsung_status::*;

#[test]
fn each_decision_reads_only_its_own_bit() {
    for others in 0..=0xffu32 {
        let rest = (others << 2) | (0xffff_fc00 * (others & 1));
        assert!(!tx_ready(rest) && !rx_ready(rest), "{rest:#x}");
        assert!(tx_ready(rest | UTRSTAT_TXBE) && !rx_ready(rest | UTRSTAT_TXBE));
        assert!(rx_ready(rest | UTRSTAT_RXDR) && !tx_ready(rest | UTRSTAT_RXDR));
    }
}

#[test]
fn the_registers_are_where_the_part_has_them() {
    assert_eq!((UTRSTAT, UTXH, URXH), (0x10, 0x20, 0x24));
    assert_eq!((UTRSTAT_RXDR, UTRSTAT_TXBE), (1, 2));
}

#[test]
fn apple_s5l_uart_is_the_samsung_kind() {
    let at = NEEDLES.iter().position(|n| *n == b"apple,s5l-uart").expect("matched");
    assert_eq!(kind(at), UartKind::Samsung);
    let before = [UartKind::Pl011, UartKind::Ns16550, UartKind::Ns16550, UartKind::MiniUart];
    for (i, k) in before.iter().enumerate() {
        assert_eq!(kind(i), *k, "{:?}", core::str::from_utf8(NEEDLES[i]));
    }
}
