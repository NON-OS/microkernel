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

//! The volume key on the stack is wiped on every way out of a format, a
//! session volume's open and a mount (format_volume.rs, session.rs,
//! mount_volume.rs), not only the one that installs it: each is given a
//! buffer filled with a pattern, each error is forced in turn, and after
//! each every byte of the buffer is zero. The installed state holds its own
//! copy.

use super::super::error::VolumeError;
use super::super::format_volume::format_in;
use super::super::mount_volume::mount_in;
use super::super::session::open_session_in;
use super::{open_key, turn};
use crate::fs::blockfs::BlockFsError;
use crate::hardware::block_device::BlockDeviceError;
use crate::security::keyring_capsule::KeyringCapsuleError;
use crate::stand_in::{keyring, ram, rng, volume};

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

#[test]
fn a_session_volume_wipes_its_key_whichever_way_it_ends() {
    let _turn = turn();
    for (from, only) in rng::cases(2) {
        let mut key = filled();
        rng::fail_at(Some(from), only);
        assert_eq!(open_session_in(&mut key, false), Err(VolumeError::NoRandomness));
        wiped(&key, "a draw refused");
    }

    let mut key = filled();
    rng::fail_from(None);
    ram::fail_start(true);
    assert_eq!(
        open_session_in(&mut key, false),
        Err(VolumeError::Device(BlockDeviceError::OutOfRange))
    );
    wiped(&key, "the RAM disk did not start");
    ram::fail_start(false);

    let mut key = filled();
    volume::fail_format(true);
    assert_eq!(open_session_in(&mut key, false), Err(VolumeError::BlockFs(BlockFsError::NotFound)));
    wiped(&key, "the format failed");
    assert_eq!(open_key(), None);
    volume::fail_format(false);

    let mut key = filled();
    rng::fail_from(None);
    assert_eq!(open_session_in(&mut key, false), Ok(()));
    wiped(&key, "installed");
    assert_eq!(open_key().map(|k| k.to_vec()), Some(rng::given()[0].clone()));

    let mut key = filled();
    assert_eq!(open_session_in(&mut key, false), Ok(()), "a volume is already open");
    wiped(&key, "already open");
}

#[test]
fn a_mount_wipes_its_key_whichever_way_it_ends() {
    let _turn = turn();
    let mut key = filled();
    keyring::answer(None);
    assert_eq!(mount_in(&mut key, 1), Err(VolumeError::Keyring(KeyringCapsuleError::NotFound)));
    wiped(&key, "the keyring had none");

    for len in [0, 31, 33, 64] {
        let mut key = filled();
        keyring::answer(Some(vec![0x3c; len]));
        assert_eq!(mount_in(&mut key, 1), Err(VolumeError::BadKeyLength), "{len} bytes");
        wiped(&key, "a key of the wrong length");
    }

    let mut key = filled();
    keyring::answer(Some(vec![0x3c; 32]));
    assert_eq!(mount_in(&mut key, 1), Err(VolumeError::BlockFs(BlockFsError::NotFormatted)));
    wiped(&key, "nothing to mount");
    assert_eq!(open_key(), None);

    let mut key = filled();
    keyring::answer(Some(vec![0x3c; 32]));
    volume::mounts(true);
    assert_eq!(mount_in(&mut key, 1), Ok(()));
    wiped(&key, "installed");
    assert_eq!(open_key(), Some([0x3c; 32]), "the state holds the key the keyring gave");
}

const MOUNT: &str = include_str!("../../../../src/fs/blockfs_volume/mount_volume.rs");

// The keyring's answer is wiped to its capacity before its length is even
// judged, so a refused length leaves nothing behind either.
#[test]
fn the_keyring_answer_is_wiped_to_its_capacity_before_it_is_judged() {
    let body = &MOUNT[MOUNT.find("fn fetch_and_mount(").expect("fetch_and_mount")..];
    let taken = body.find("let taken = key_to_array(&bytes, key);").expect("the copy");
    let resized = body.find("bytes.resize(bytes.capacity(), 0);").expect("to its capacity");
    let wipe = body.find("secure_zero(&mut bytes);").expect("the wipe");
    let judged = body.find("taken?;").expect("the length judged");
    assert!(taken < resized && resized < wipe && wipe < judged);
}
