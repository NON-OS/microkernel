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

//! The review key of this machine: an Ed25519 seed the market makes once
//! from the random source of the kernel and keeps in its own folder. It
//! names the machine on every review written here, and nothing else.

use nonos_app_skeleton::clients::vfs;
use nonos_ed25519::KeyPair;
use nonos_libc::{mk_getpid, random_fill};

use super::files::{KEY, KEY_ASIDE, KEY_READ_MOST, KEY_SIDE};
use super::keep::{read_whole, write};
use crate::boot_index::say;

pub enum Key {
    /// No key yet: one is made with the first review.
    Absent,
    Held(KeyPair),
}

/// The kept key; None when it cannot be read now, or is not a key and
/// could not be set aside, so it is asked again and never written over.
pub fn read() -> Option<Key> {
    let raw = read_whole(KEY, KEY_READ_MOST)?;
    if raw.is_empty() {
        return Some(Key::Absent);
    }
    if let Ok(seed) = <[u8; 32]>::try_from(&raw[..]) {
        return Some(Key::Held(KeyPair::from_seed(seed)));
    }
    match write(KEY_ASIDE, KEY_SIDE, &raw) {
        Ok(()) => {
            say(b"[MARKET] the kept review key is not a key; set aside, a new one is made\n");
            Some(Key::Absent)
        }
        Err(_) => None,
    }
}

/// A new key, kept on the disk before it is used. A key that did not reach
/// the disk is taken back from the store too, so no review is ever signed
/// by a key the next boot does not have.
pub fn make() -> Option<KeyPair> {
    let mut seed = [0u8; 32];
    if random_fill(&mut seed) < 0 || seed == [0; 32] {
        say(b"[MARKET] no random bytes for a review key\n");
        return None;
    }
    if let Err(why) = write(KEY, KEY_SIDE, &seed) {
        let _ = vfs::unlink(mk_getpid(), KEY);
        say(&[b"[MARKET] the review key was not kept: ", why.as_bytes(), b"\n"].concat());
        return None;
    }
    Some(KeyPair::from_seed(seed))
}
