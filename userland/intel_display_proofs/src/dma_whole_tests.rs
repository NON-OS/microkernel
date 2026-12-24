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

//! A scanout grant is used only whole and on a bus page, and dma_pair.rs
//! gives back any other unused, answering it as refused.

use crate::dma_whole::{whole, E_GRANT_SHORT};

#[test]
fn only_a_whole_grant_on_a_page_is_used() {
    let frame = 1920 * 1080 * 4;
    assert!(whole(frame, 0x8000_0000, frame));
    assert!(whole(frame + 4096, 0x8000_0000, frame), "a longer grant is whole");
    assert!(!whole(frame - 4096, 0x8000_0000, frame), "a page short");
    assert!(!whole(frame - 1, 0x8000_0000, frame), "a byte short");
    assert!(!whole(frame, 0x8000_0040, frame), "off its page");
    assert!(!whole(0, 0, frame), "nothing granted");
    assert_eq!(E_GRANT_SHORT, -14);
}

#[test]
fn every_scanout_grant_goes_through_it_and_back_when_refused() {
    let pair = include_str!("../../capsule_driver_intel_display/src/dma_pair.rs");
    let at = pair.find("if !whole(out.length, out.device_addr, len) {").expect("held");
    let rest = &pair[at..];
    let back = rest.find("let _ = mk_dma_unmap(out.grant_id);").expect("given back");
    let refused = rest.find("return Err(IntelError::Broker(E_GRANT_SHORT));").expect("refused");
    assert!(back < refused);
    assert!(rest.find("Ok(out)").is_some_and(|ok| refused < ok));
    assert_eq!(pair.matches("dma_map_into(").count(), 1, "one map call, in `one`");
}
