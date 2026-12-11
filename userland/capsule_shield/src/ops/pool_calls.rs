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

//! The calls the last deposit or spend made, held for the window to read
//! in pieces: a settlement is some 56 kB and a message carries 16 KiB.

use std::sync::Mutex;

use shield_pool_wallet::Call;
use shield_wire::{hex, Values};

use super::{refuse, Answer};

static CALLS: Mutex<Vec<Call>> = Mutex::new(Vec::new());

/// The bytes of one piece: 12,002 characters of hex in the answer.
const PIECE: usize = 6_000;
const BUSY: &str = "the shield is busy";

/// Keep `calls` and name each in `v`: `call` is `0x to|wei|bytes`, in the
/// order the account sends them.
pub(super) fn keep(v: &mut Values, calls: Vec<Call>) -> Result<(), String> {
    for c in &calls {
        v.put("call", &format!("{}|{}|{}", hex(&c.to), c.value, c.data.len()));
    }
    *CALLS.lock().map_err(|_| String::from(BUSY))? = calls;
    Ok(())
}

pub(super) fn clear() {
    if let Ok(mut calls) = CALLS.lock() {
        calls.clear();
    }
}

/// One piece of the calldata of a kept call, from `offset`.
pub fn pool_call(f: &[&str]) -> Answer {
    let [index, offset] = f else { return refuse("Name the call and the offset.") };
    let (Ok(index), Ok(offset)) = (index.parse::<usize>(), offset.parse::<usize>()) else {
        return refuse("The call and the offset are numbers.");
    };
    let calls = CALLS.lock().map_err(|_| String::from(BUSY))?;
    let Some(rest) = calls.get(index).and_then(|c| c.data.get(offset..)) else {
        return refuse("No such call.");
    };
    let piece = rest.get(..PIECE).unwrap_or(rest);
    let mut v = Values::new();
    v.put("data", &hex(piece)).put("left", &rest.len().saturating_sub(piece.len()).to_string());
    Ok(v)
}

#[cfg(test)]
#[path = "pool_calls_test.rs"]
mod tests;
