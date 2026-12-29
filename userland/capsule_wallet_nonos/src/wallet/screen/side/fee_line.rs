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

//! What the network fee can come to, under the amount of a form, before
//! anything is reviewed: a line in ink, and in amber once it is more than
//! a tenth of the ETH it moves. The review says the exact figure.

use alloc::format;
use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;

use crate::wallet::look::ink::DIM;
use crate::wallet::look::kind::Kind;
use crate::wallet::look::pen::wrapped;
use crate::wallet::send::dear::{about, dear};
use crate::wallet::send::exact::exact_text;
use crate::wallet::state::State;

/// The lowest place shown, a millionth of an ETH, always rounded up.
const PLACE: u128 = 1_000_000_000_000;

/// An amber notice for the foot: its head and its words.
pub type Note = (String, String);

/// The line from `y`, `w` wide, for a call of about `gas`; `eth` is the
/// ETH it moves, 0 for a token. The y under it, and, when the fee is more
/// than a tenth of that, the amber notice the foot holds above its buttons
/// in place of the line, so it is whole wherever the review is offered.
pub fn fee_line(
    state: &State,
    fb: &mut PaintBuffer,
    (x, y, w): (u32, u32, u32),
    gas: u64,
    eth: u128,
) -> (u32, Option<Note>) {
    if !state.reads.fee_ready {
        return (y, None);
    }
    let most = about(gas, state.reads.fee_wei);
    let figure = exact_text(most.div_ceil(PLACE).saturating_mul(PLACE), 18);
    if let Some(words) = dear(most, eth) {
        return (y, Some((format!("Network fee of up to about {figure} ETH"), words)));
    }
    let words = format!("The network fee is at most about {figure} ETH.");
    (y + wrapped(fb, x, y, w, Kind::Hint, &words, DIM), None)
}
