// NONOS Operating System (AGPL-3.0-or-later)
//! The keyboard and trackpad laid out as an M5 declares them: Fn in a 7-bit
//! field beside Eject, a trackpad that is a mouse until its fingers are
//! read, and interfaces of a vendor that disturb nothing.

use crate::model::keyboard::A;
use crate::model::m5::{keys, moved, KEYBOARD, TRACKPAD, VENDOR};
use crate::model::mac::{Mac, KEYBOARD_AT};
use crate::pad_wire::{range, report, tip};

const PAD_AT: u8 = 1;
const UP: u8 = 0x52;
const EJECT: u8 = 1;

fn up() -> Mac {
    let mut mac = Mac::up();
    mac.describe(KEYBOARD_AT, KEYBOARD);
    mac.describe(PAD_AT, TRACKPAD);
    assert_eq!(mac.turn().len(), 0);
    assert_eq!(mac.driver.interfaces.counts.ignored, 0);
    mac
}

fn touch(mac: &mut Mac, iface: u8, bytes: &[u8]) -> Vec<String> {
    mac.report(iface, bytes);
    mac.turn()
}

#[test]
fn any_value_of_the_fn_field_is_fn_and_eject_beside_it_is_not() {
    for field in 1..0x80 {
        let mut mac = up();
        assert_eq!(touch(&mut mac, KEYBOARD_AT, &keys(&[UP], field << 1)), ["+0x1207"]);
    }
    let mut mac = up();
    assert_eq!(touch(&mut mac, KEYBOARD_AT, &keys(&[UP], EJECT)), ["+0x1201"]);
    assert_eq!(touch(&mut mac, KEYBOARD_AT, &keys(&[], EJECT)), ["-0x1201"]);
    assert_eq!(touch(&mut mac, KEYBOARD_AT, &[0x52, 0x1F]).len(), 0, "no seek key does anything");
}

#[test]
fn the_pad_moves_and_clicks_with_no_finger_in_its_reports() {
    let mut mac = up();
    assert_eq!(touch(&mut mac, PAD_AT, &moved(0, 5, -3)), ["move 5,-3"]);
    assert_eq!(touch(&mut mac, PAD_AT, &moved(1, -128, 127)), ["move -128,127", "+button1"]);
    assert_eq!(touch(&mut mac, PAD_AT, &moved(1, 0, 0)).len(), 0);
    assert_eq!(touch(&mut mac, PAD_AT, &moved(2, 0, 0)), ["-button1", "+button2"]);
    assert_eq!(touch(&mut mac, PAD_AT, &moved(0, 0, 0)), ["-button2"]);
    assert_eq!(mac.driver.interfaces.counts.unknown, 0);
    for of_a_vendor in [&[&[0x44][..], &[1; 1751]].concat()[..], &[0x3F; 17]] {
        assert_eq!(touch(&mut mac, PAD_AT, of_a_vendor).len(), 0);
    }
    assert_eq!(mac.driver.interfaces.counts.unknown, 2);
}

#[test]
fn a_click_of_the_mouse_is_let_go_by_a_bad_report_a_gap_and_a_close() {
    let ends: [fn(&mut Mac); 4] = [
        |mac| mac.report(PAD_AT, &moved(1, 0, 0)[..2]),
        |mac| {
            mac.lose_one();
            mac.report(KEYBOARD_AT, &keys(&[], 0));
        },
        |mac| mac.close(),
        |mac| mac.describe(PAD_AT, VENDOR),
    ];
    for end in ends {
        let mut mac = up();
        assert_eq!(touch(&mut mac, PAD_AT, &moved(1, 0, 0)), ["+button1"]);
        end(&mut mac);
        assert_eq!(mac.turn(), ["-button1"]);
    }
}

#[test]
fn the_first_finger_report_ends_the_mouse_and_the_surface_alone_does_not() {
    let mut mac = up();
    mac.feature(PAD_AT, &range((-1000, -500), (3000, 1500)));
    assert_eq!(touch(&mut mac, PAD_AT, &moved(1, 4, 0)), ["move 4,0", "+button1"]);
    assert_eq!(touch(&mut mac, PAD_AT, &report(0, &[tip(1, 0, 0)])), ["-button1"]);
    assert_eq!(touch(&mut mac, PAD_AT, &moved(1, 4, 0)).len(), 0);
}

#[test]
fn the_interfaces_of_a_vendor_are_counted_and_leave_the_keyboard_alone() {
    let mut mac = up();
    (4..7).for_each(|at| mac.describe(at, VENDOR));
    mac.report(KEYBOARD_AT, &keys(&[A], 0));
    for n in 0..40 {
        mac.report(4 + n % 3, &[0xE0, n, n, n, n]);
        mac.report(4 + n % 3, &[&[0xC0][..], &[n; 107]].concat());
    }
    assert_eq!(mac.turn(), ["+a"]);
    assert_eq!(mac.turn().len(), 0);
    let counts = mac.driver.interfaces.counts;
    assert_eq!((counts.ignored, counts.unknown, counts.refused), (3, 80, 0));
    assert_eq!(touch(&mut mac, KEYBOARD_AT, &keys(&[], 0)), ["-a"]);
}
