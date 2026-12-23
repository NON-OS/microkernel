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

//! The address of the shielded pool account at tree depth 26 that the
//! recovery words open: account 0 under the pool path, its nox1 text and
//! the short fingerprint to compare two copies by eye. The words arrive
//! with the request and are dropped with it; nothing is stored.

use shield_wire::Values;
use shielded_pool_core::keys::{Keys, Phrase};

use super::{refuse, Answer};

/// The first pool account of the words. Refused when the field is missing
/// or the words are not a recovery phrase; the refusal never repeats them.
pub fn pool_address(f: &[&str]) -> Answer {
    let [words] = f else { return refuse("Name the recovery words.") };
    let Ok(phrase) = Phrase::parse(words) else {
        return refuse("These are not recovery words.");
    };
    let address = phrase
        .seed("")
        .and_then(|seed| Keys::from_seed(&seed, 0))
        .and_then(|keys| keys.address())
        .map_err(|_| String::from("The pool keys could not be derived."))?;
    let mut v = Values::new();
    v.put("address", &address.text());
    v.put("fingerprint", &address.fingerprint());
    Ok(v)
}

#[cfg(test)]
#[path = "pool_address_test.rs"]
mod tests;

#[cfg(test)]
#[path = "pool_backup_test.rs"]
mod backup;

#[cfg(test)]
#[path = "pool_lonewolf_test.rs"]
mod lonewolf;
