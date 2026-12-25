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

// The IPC message key made at boot (src/ipc/nonos_channel/hash.rs): the
// random bytes it is drawn from, and the key's own copy on the way to the
// store, read zero after a draw refused and after a key kept, and the key
// kept is the one those bytes derive.

use crate::crypto::{random_api::GIVE, take_wipes};
use crate::ipc::nonos_channel::hash::{compute_checksum, init_from};
use crate::ipc::nonos_channel::verify;

#[test]
fn a_refused_draw_leaves_both_buffers_zero() {
    GIVE.set(None);
    let (mut drawn, mut key) = ([0x5Au8; 32], [0x5Au8; 32]);
    take_wipes();
    assert_eq!(init_from(&mut drawn, &mut key), Err("rng failed to seed IPC MAC key"));
    assert_eq!(drawn, [0; 32]);
    assert_eq!(key, [0; 32]);
    assert_eq!(take_wipes(), (2, 32, true));
}

#[test]
fn a_kept_key_leaves_both_buffers_zero_and_is_the_derived_one() {
    GIVE.set(Some(0xA5));
    let (mut drawn, mut key) = ([0x5Au8; 32], [0x5Au8; 32]);
    take_wipes();
    assert_eq!(init_from(&mut drawn, &mut key), Ok(()));
    assert_eq!(drawn, [0; 32]);
    assert_eq!(key, [0; 32]);
    assert_eq!(take_wipes(), (2, 32, true));

    let kept = blake3::derive_key("NONOS:IPC:SECRET:v1", &[0xA5; 32]);
    let mac = blake3::Hasher::new_keyed(&kept)
        .update(b"NONOS:IPC:MAC:v1")
        .update(b"from")
        .update(&[0xF0])
        .update(b"to")
        .update(&7u64.to_le_bytes())
        .update(b"body")
        .finalize();
    let tail: [u8; 8] = mac.as_bytes()[24..].try_into().expect("eight bytes");
    let sum = u64::from_le_bytes(tail);
    assert_eq!(compute_checksum("from", "to", b"body", 7), Ok(sum));
    assert!(verify("from", "to", b"body", 7, sum));
    assert!(!verify("from", "to", b"body", 7, sum ^ 1));
}
