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

//! The job `fg` or `bg` names: its number, or with none the latest.

use alloc::vec::Vec;

use crate::jobs::{job_said, latest};
use crate::term::state::State;

pub enum Picked {
    Job(u32),
    /// What to say instead: no job, or a word that names none.
    Said(Vec<u8>),
}

/// `%1` reads as `1`, as other shells write a job.
pub fn pick(state: &State, argv: &[&[u8]], verb: &str) -> Picked {
    let Some(word) = argv.get(1) else {
        return match latest(state) {
            Some(id) => Picked::Job(id),
            None => Picked::Said(job_said::none_to(verb)),
        };
    };
    let word = word.strip_prefix(b"%").unwrap_or(word);
    let Some(id) = core::str::from_utf8(word).ok().and_then(|s| s.parse::<u32>().ok()) else {
        return Picked::Said(job_said::not_a_number(verb));
    };
    match state.jobs.get(id) {
        Some(_) => Picked::Job(id),
        None => Picked::Said(job_said::no_such(verb, id)),
    }
}
