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

//! `nonos dev confirm CODE`: the code the console shows, typed back, which
//! grants what `nonos dev grant` asked (grant.rs). A code that is not the
//! one shown grants nothing, and the kernel logs it.

use nonos_dev::{word_of, WORDS};
use nonos_libc::mk_dev_grant_confirm;

use super::grant::say;
use crate::term::state::State;

pub(super) fn confirm(state: &mut State, args: &[&[u8]]) -> bool {
    let code = match args {
        [c] => core::str::from_utf8(c).ok().and_then(|c| c.parse::<u32>().ok()),
        _ => None,
    };
    let Some(code) = code else {
        return say(state, b"usage: nonos dev confirm CODE   (the six digits the console shows)");
    };
    let got = mk_dev_grant_confirm(code);
    if got < 0 {
        return say(
            state,
            b"nonos dev confirm: not the code the console showed; nothing was granted",
        );
    }
    let held: alloc::vec::Vec<&str> = WORDS
        .iter()
        .filter(|(_, b)| got as u64 & b == *b)
        .filter_map(|(_, b)| word_of(*b))
        .collect();
    say(
        state,
        alloc::format!("nonos dev confirm: granted; the app may now {}", held.join(", "))
            .as_bytes(),
    )
}
