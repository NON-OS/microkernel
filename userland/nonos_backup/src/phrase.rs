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
//! The recovery words a file held, as numbers of the word list, wiped when
//! they go and never written out by a debug print.

use alloc::vec::Vec;

use nonos_hd::bip39::{word_index, words_to_entropy, MAX_WORDS};
use nonos_lock::wipe::{secure_zero, secure_zero_words};

use crate::job::text;

#[derive(Clone, PartialEq, Eq)]
pub struct Phrase {
    count: u8,
    indices: [u16; MAX_WORDS],
}

impl Phrase {
    /// The words of a file's text: taken only when they are written as a
    /// save writes them, are of the list, and carry their checksum.
    pub fn read(words: &[u8]) -> Option<Phrase> {
        let mut p = Phrase { count: 0, indices: [0; MAX_WORDS] };
        for word in words.split(|b| *b == b' ') {
            *p.indices.get_mut(usize::from(p.count))? = word_index(word)?;
            p.count += 1;
        }
        let mut entropy = words_to_entropy(p.words())?;
        secure_zero(&mut entropy.0);
        let mut again: Vec<u8> = text(p.words())?;
        let same = again == words;
        secure_zero(&mut again);
        same.then_some(p)
    }

    pub fn words(&self) -> &[u16] {
        &self.indices[..usize::from(self.count)]
    }
}

impl core::fmt::Debug for Phrase {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} words", self.count)
    }
}

impl Drop for Phrase {
    fn drop(&mut self) {
        secure_zero_words(&mut self.indices);
    }
}
