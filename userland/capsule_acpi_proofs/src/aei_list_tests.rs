// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.
//! Naming the machine's audio when it cannot play.
//! GPIO_EVENT's LIST body as the GPIO driver reads it: a count, then five
//! octets a pin, every flag in its own bit, and no more pins than fill a
//! 512-octet reply.

use crate::aei_list::{list, LISTED};
use nonos_aml::aei::AeiPin;

fn pin(pin: u16, edge: bool, polarity: u8, shared: bool, wake: bool, debounce: u16) -> AeiPin {
    AeiPin { pin, edge, polarity, shared, wake, debounce_centi_ms: debounce }
}

#[test]
fn each_pin_is_five_octets_after_the_count() {
    let pins = [pin(0x0102, true, 1, false, true, 0x0304), pin(7, false, 2, true, false, 0)];
    let b = list(&pins);
    assert_eq!(b, [2, 0, 0x02, 0x01, 0b1_0011, 0x04, 0x03, 7, 0, 0b0_1100, 0, 0]);
    assert_eq!(list(&[]), [0, 0], "a controller with no pins");
}

#[test]
fn every_flag_has_its_own_bit_and_polarity_keeps_two() {
    let bit = |p: AeiPin| list(&[p])[4];
    assert_eq!(bit(pin(0, true, 0, false, false, 0)), 0b0_0001, "edge");
    assert_eq!(bit(pin(0, false, 1, false, false, 0)), 0b0_0010, "active low");
    assert_eq!(bit(pin(0, false, 2, false, false, 0)), 0b0_0100, "both edges");
    assert_eq!(bit(pin(0, false, 0xff, false, false, 0)), 0b0_0110, "polarity cut to two bits");
    assert_eq!(bit(pin(0, false, 0, true, false, 0)), 0b0_1000, "shared");
    assert_eq!(bit(pin(0, false, 0, false, true, 0)), 0b1_0000, "wake");
}

#[test]
fn no_more_pins_than_fill_a_reply_are_listed() {
    assert_eq!(LISTED, (512 - 4 - 2) / 5);
    let many: Vec<AeiPin> = (0..300).map(|n| pin(n, false, 0, false, false, 0)).collect();
    for n in [LISTED - 1, LISTED, LISTED + 1, 300] {
        let b = list(&many[..n]);
        let kept = n.min(LISTED);
        assert_eq!(u16::from_le_bytes([b[0], b[1]]) as usize, kept, "{n} pins");
        assert_eq!(b.len(), 2 + 5 * kept, "{n} pins");
        assert!(4 + b.len() <= 512, "{n} pins overflow the reply");
    }
}
