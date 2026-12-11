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

use nonos_ed25519::KeyPair;
use nonos_libc::random_fill;

use super::files::{KEY, KEY_SIDE};
use super::keep::{read_whole, write};
use crate::boot_index::say;

pub enum Key {
    /// No key yet: one is made with the first review.
    Absent,
    Held(KeyPair),
}

/// The key kept, or None to ask again. A file that is not one seed is said
/// and replaced by the next key made: no review was signed by it.
pub fn read() -> Option<Key> {
    let raw = read_whole(KEY, 32)?;
    if raw.is_empty() {
        return Some(Key::Absent);
    }
    match <[u8; 32]>::try_from(&raw[..]) {
        Ok(seed) => Some(Key::Held(KeyPair::from_seed(seed))),
        Err(_) => {
            say(b"[MARKET] the kept review key is not a key; a new one is made\n");
            Some(Key::Absent)
        }
    }
}

/// A new key, kept on the disk first: None when the kernel gave no random
/// bytes or the key could not be kept, so no review is signed by a key the
/// next boot would not have.
pub fn make() -> Option<KeyPair> {
    let mut seed = [0u8; 32];
    if random_fill(&mut seed) < 0 || seed == [0; 32] {
        say(b"[MARKET] no random bytes for a review key\n");
        return None;
    }
    if let Err(why) = write(KEY, KEY_SIDE, &seed) {
        say(&[b"[MARKET] the review key was not kept: ", why.as_bytes(), b"\n"].concat());
        return None;
    }
    Some(KeyPair::from_seed(seed))
}
