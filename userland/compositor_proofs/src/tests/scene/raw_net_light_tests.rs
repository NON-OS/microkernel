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
//! The band's marks are glyphs, each set pixel in its colour (on or dim), the

//! The raw network light: a lab build's net.raw while a raw socket is open,
//! a light of its own beside the camera's and the microphone's.

use crate::state::indicator::{Indicators, Refused, KIND_CAMERA, KIND_MICROPHONE, KIND_RAW_NET};

#[test]
fn raw_network_is_its_own_light_and_its_holders_are_reaped() {
    let mut i = Indicators::default();
    assert_eq!(i.apply(KIND_RAW_NET, true, 50), Ok(true), "lit");
    assert!(i.shown(KIND_RAW_NET) && !i.shown(KIND_CAMERA) && !i.shown(KIND_MICROPHONE));
    assert_eq!(i.apply(KIND_CAMERA, true, 51), Ok(true), "the camera is a light of its own");
    assert!(i.reap(|p| p != 50), "net.raw gone: its light goes out");
    assert!(!i.shown(KIND_RAW_NET) && i.shown(KIND_CAMERA));
    assert_eq!(i.apply(5, true, 50), Err(Refused::Kind));
    assert!(!i.shown(4) && !i.shown(0));
}
