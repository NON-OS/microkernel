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

//! A join's passphrase is held in one place and cleared there: one heap
//! buffer that moving the request from the panel to the worker does not
//! copy, wiped when the request is dropped.

use super::secret::Secret;

#[test]
fn the_passphrase_does_not_travel_with_the_request() {
    // What a move copies is a pointer and a length, never the bytes.
    assert!(core::mem::size_of::<Secret>() <= 2 * core::mem::size_of::<usize>());
    let s = Secret::new(b"correct horse battery");
    let at = s.as_slice().as_ptr();
    // Into a box, as the request is handed to the worker, and out again.
    let boxed = alloc::boxed::Box::new(s);
    assert_eq!(boxed.as_slice().as_ptr(), at, "the bytes stay where they were");
    let back = *boxed;
    assert_eq!(back.as_slice().as_ptr(), at);
    assert_eq!(back.as_slice(), b"correct horse battery");
}

#[test]
fn a_passphrase_longer_than_the_field_is_cut_to_it() {
    let long = [b'x'; 400];
    let s = Secret::new(&long);
    assert_eq!(s.as_slice().len(), super::super::cache::STRING_CAP);
}

// The buffer is cleared, volatile, before it is let go of, whichever thread
// drops the request: freed memory cannot be read to show it, so the drop is
// held to what it does.
#[test]
fn dropping_the_request_wipes_the_passphrase_first() {
    let src = include_str!("../../capsule_settings/src/settings/state/wifi/secret.rs");
    let drop = &src[src.find("impl Drop for Secret").expect("a drop")..];
    let body = &drop[..drop.find("\n}\n").expect("the drop ends")];
    assert!(body.contains("wipe(&mut self.bytes[..]);"), "{body}");
    let wipe = include_str!("../../nonos_wifi_client/src/wipe.rs");
    assert!(wipe.contains("write_volatile(b, 0)"), "a write the compiler keeps");
    // Every passphrase the panel hands on goes through a Secret, and the
    // panel's own buffer is wiped as it does.
    let join = include_str!("../../capsule_settings/src/settings/state/wifi/join.rs");
    let now = &join[join.find("pub fn join_now").expect("join_now")..];
    let made = now.find("Secret::new(state.wifi_pass.text.as_slice())").expect("a secret");
    let cleared = now.find("clear_passphrase(state);").expect("the buffer cleared");
    assert!(made < cleared);
}
