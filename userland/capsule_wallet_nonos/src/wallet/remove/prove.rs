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

//! Whether the person can bring the wallet back: the words typed are its
//! words, or the key typed its key. Both sides are wiped on every way out.

use zeroize::{Zeroize, Zeroizing};

use crate::wallet::accounts::{ensure_root, root_id, words};
use crate::wallet::ipc::{export_secret, word_indices};
use crate::wallet::state::{State, WORDS_NONE, WORDS_UNREAD};

pub const OTHER_WORDS: &str = "These are not the words of this wallet.";
pub const OTHER_KEY: &str = "This is not the key of this wallet.";
const NOT_WORDS: &str = "That is not a whole phrase. Type every word, one space between them.";
const NOT_A_KEY: &str = "That is not a private key: it is 64 hex digits.";
const SILENT: &str = "The keyring did not answer, so this could not be checked. Try again.";

/// Compare what was typed with what the keyring holds.
pub fn check(state: &mut State) {
    ensure_root(state);
    if state.acct.words == WORDS_UNREAD {
        words(state);
    }
    let (port, owner, root) = (state.vault.keyring_port, state.vault.owner_pid, root_id(state));
    let typed = state.remove.typed.as_bytes();
    let said = if state.acct.words == WORDS_NONE {
        let mut held = Zeroizing::new([0u8; 32]);
        key(typed).and_then(|k| {
            export_secret(port, owner, root, &mut held).map_err(|_| SILENT)?;
            same(&*k, &*held).then_some(()).ok_or(OTHER_KEY)
        })
    } else {
        let mut held = Zeroizing::new([0u16; 24]);
        phrase(typed).and_then(|(n, w)| {
            let count = word_indices(port, owner, root, &mut held).map_err(|_| SILENT)?;
            let all = usize::from(count) == n && same(&*w, &*held);
            all.then_some(()).ok_or(OTHER_WORDS)
        })
    };
    state.remove.typed.zeroize();
    (state.remove.proved, state.remove.said) = (said.is_ok(), said.err());
}

/// The words typed, as places in the list; None past the last is zero.
pub fn phrase(typed: &[u8]) -> Result<(usize, Zeroizing<[u16; 24]>), &'static str> {
    let mut out = Zeroizing::new([0u16; 24]);
    let mut n = 0;
    for word in typed.split(|b| *b == b' ').filter(|w| !w.is_empty()) {
        let slot = out.get_mut(n).ok_or(NOT_WORDS)?;
        *slot = nonos_hd::bip39::word_index(word).ok_or(NOT_WORDS)?;
        n += 1;
    }
    matches!(n, 12 | 15 | 18 | 21 | 24).then_some((n, out)).ok_or(NOT_WORDS)
}

/// A key as it is exported, 64 hex digits with or without 0x.
pub fn key(typed: &[u8]) -> Result<Zeroizing<[u8; 32]>, &'static str> {
    let hex = typed.strip_prefix(b"0x").unwrap_or(typed);
    let digit = |b: u8| char::from(b).to_digit(16).ok_or(NOT_A_KEY);
    if hex.len() != 64 {
        return Err(NOT_A_KEY);
    }
    let mut out = Zeroizing::new([0u8; 32]);
    for (slot, two) in out.iter_mut().zip(hex.chunks_exact(2)) {
        *slot = (digit(two[0])? << 4 | digit(two[1])?) as u8;
    }
    Ok(out)
}

/// Every place compared, whatever the first difference.
fn same<T: Copy + Into<u32>>(a: &[T], b: &[T]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0, |d, (x, y)| d | ((*x).into() ^ (*y).into())) == 0
}
