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
//! Drawing the words of a new wallet, a bounded time per request. About one
//! draw in 4,096 carries the LONEWOLF tag, so on a slow machine the look can
//! outlast any wait: a slice that ends without them says More, and the
//! caller asks again. Draws are independent, so nothing is lost between
//! slices. Pure, so the wallet proofs run it with a clock of their own.

use nonos_hd::bip39::{entropy_to_words, lonewolf_tagged, MAX_WORDS};
use nonos_hd::wipe;

/// 24 words carrying the LONEWOLF tag; 12-word wallets still open, and
/// recovery takes every BIP39 length.
pub const WORDS: usize = 24;
/// How long one slice draws, well inside the 4 s the wallet waits, with the
/// key still to derive.
pub const SLICE_MS: i64 = 200;
/// The most draws of one slice, for a clock that stands still.
pub const MOST: u32 = 65_536;
/// Draws in a row that no source filled before the machine is said to have
/// no randomness. A draw that is filled and not tagged is never counted.
pub const DRY: u32 = 64;
const LOOK_EVERY: u32 = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drawn {
    /// Tagged words are in the buffer.
    Words,
    /// The slice ended without them: ask again.
    More,
    /// No source gave randomness.
    Dry,
}

/// One slice: `gather` fills 32 bytes or says no source could, `now` is the
/// uptime in ms, `rest` yields to others while a source is awaited.
pub fn slice(
    words: &mut [u16; MAX_WORDS],
    mut gather: impl FnMut(&mut [u8; 32]) -> bool,
    now: impl Fn() -> i64,
    rest: impl Fn(),
) -> Drawn {
    let started = now();
    let mut dry = 0;
    for draw in 1..=MOST {
        let mut entropy = [0u8; 32];
        if gather(&mut entropy) {
            dry = 0;
            // The checksum is computed by the crate, so the words always
            // validate on entry.
            let whole = entropy_to_words(&entropy, words) == Some(WORDS);
            wipe(&mut entropy);
            if whole && lonewolf_tagged(&words[..WORDS]) {
                return Drawn::Words;
            }
        } else {
            dry += 1;
            if dry == DRY {
                return Drawn::Dry;
            }
            rest();
        }
        if draw % LOOK_EVERY == 0 && now().wrapping_sub(started) >= SLICE_MS {
            break;
        }
    }
    Drawn::More
}
