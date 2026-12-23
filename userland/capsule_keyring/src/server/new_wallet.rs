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
//! One request, one wallet. The caller names a creation by a ticket and
//! repeats the request until it holds the words: a request whose answer was
//! lost is answered with the wallet it made, and while that wallet is held
//! no other ticket of the same caller makes one. Pure but for what it is
//! handed, so the wallet proofs drive it with lost answers and restarts.

use nonos_hd::bip39::MAX_WORDS;

use super::new_words::Drawn;
use crate::protocol::{EBUSY, EINPROGRESS, EINVAL};
use crate::store::Store;

pub type Phrase = [u16; MAX_WORDS];

/// The wallet `ticket` stands for, its id, with its words in `words`: the
/// one it made before, read back by `again`, or one made now from what
/// `draw` finds and `keep` stores whole or not at all.
pub fn create(
    store: &mut Store,
    (owner, ticket): (u32, u64),
    words: &mut Phrase,
    draw: impl FnOnce(&mut Phrase) -> Drawn,
    keep: impl FnOnce(&mut Store, &Phrase) -> Result<u32, i32>,
    again: impl FnOnce(&mut Store, u32, &mut Phrase) -> bool,
) -> Result<u32, i32> {
    match store.made(owner) {
        Some((by, id)) if by == ticket => {
            return if again(store, id, words) { Ok(id) } else { Err(EINVAL) };
        }
        Some(_) => return Err(EBUSY),
        None => {}
    }
    match draw(words) {
        Drawn::Words => {
            let id = keep(store, words)?;
            store.note_made(owner, ticket, id);
            Ok(id)
        }
        Drawn::More => Err(EINPROGRESS),
        Drawn::Dry => Err(EINVAL),
    }
}
