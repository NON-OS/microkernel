// NONOS Operating System (AGPL-3.0-or-later)
//! A hand on the trackpad of the model: each finger is an id, what the
//! firmware takes it for, and where it is.

use nonos_hid_decode::apple_pad::Surface;

use crate::model::keyboard::TRACKPAD;
use crate::model::mac::Mac;
use crate::pad_wire::{pad, palm, range, report, tip, Touch};

const PAD_AT: u8 = 3;
pub const THUMB: u8 = 1;
pub const TIP: u8 = 2;
pub const PALM: u8 = 7;

/// A Mac whose trackpad gave its surface, 4000 wide and 2000 deep.
pub fn up() -> Mac {
    let mut mac = Mac::up();
    mac.describe(PAD_AT, TRACKPAD);
    let answer = range((-1000, -500), (3000, 1500));
    assert_eq!(Surface::parse(&answer), Some(pad()));
    mac.feature(PAD_AT, &answer);
    assert_eq!(mac.turn().len(), 0);
    mac
}

/// One report, `button` 1 while the pad is pressed, left waiting.
pub fn lay(mac: &mut Mac, button: u8, fingers: &[(u8, u8, i16, i16)]) {
    let one = |&(id, kind, x, y): &(u8, u8, i16, i16)| match kind {
        PALM => palm(id, x, y),
        _ => Touch { kind, ..tip(id, x, y) },
    };
    let touches: Vec<Touch> = fingers.iter().map(one).collect();
    mac.report(PAD_AT, &report(button, &touches));
}

/// One report as `lay` leaves it, taken; what the driver posted.
pub fn touch(mac: &mut Mac, button: u8, fingers: &[(u8, u8, i16, i16)]) -> Vec<String> {
    lay(mac, button, fingers);
    mac.turn()
}
