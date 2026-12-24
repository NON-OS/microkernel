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

//! The volume key on the stack is wiped on every way out of a format
//! (format_volume.rs), not only the one that installs it: each is given a
//! buffer filled with a pattern, each error is forced in turn, and after
//! each every byte of the buffer is zero. The installed state holds its own
//! copy.

use super::super::error::VolumeError;
use super::super::format_volume::format_in;
use super::{open_key, turn};
use crate::fs::blockfs::BlockFsError;
use crate::security::keyring_capsule::KeyringCapsuleError;
use crate::stand_in::{keyring, rng, volume};

const FILL: u8 = 0xA5;

fn filled() -> [u8; 32] {
    [FILL; 32]
}

fn wiped(key: &[u8; 32], what: &str) {
    assert!(key.iter().all(|&b| b == 0), "{what}: the key outlived the call: {key:02x?}");
}

#[test]
fn a_format_wipes_its_key_whichever_way_it_ends() {
    let _turn = turn();
    let mut key = filled();
    rng::refuse();
    assert_eq!(format_in(&mut key, [3; 16]), Err(VolumeError::NoRandomness));
    wiped(&key, "no randomness");

    let mut key = filled();
    rng::fail_from(None);
    keyring::refuse_store(true);
    assert_eq!(format_in(&mut key, [3; 16]), Err(VolumeError::Keyring(KeyringCapsuleError::Full)));
    wiped(&key, "the keyring refused it");
    keyring::refuse_store(false);

    let mut key = filled();
    volume::fail_format(true);
    assert_eq!(format_in(&mut key, [3; 16]), Err(VolumeError::BlockFs(BlockFsError::NotFound)));
    wiped(&key, "the format failed");
    assert_eq!(open_key(), None);
    volume::fail_format(false);

    let mut key = filled();
    rng::fail_from(None);
    assert!(format_in(&mut key, [3; 16]).is_ok());
    wiped(&key, "installed");
    let held = open_key().expect("the volume holds its key");
    assert_eq!(held.to_vec(), rng::given()[0], "the state holds the key drawn");
}
