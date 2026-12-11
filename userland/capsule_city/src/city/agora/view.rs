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
//! The city shown in Spectate: the proven part of a visit, folded onto a
//! tape kept while the proven length of that visit stays the same.

use nonos_city::{City, Tape};
use nonos_eventlog::LogError;

use city_agora::Agora;

#[derive(Default)]
pub struct Visited {
    shown: Option<([u8; 16], usize, Tape)>,
}

impl Visited {
    pub fn new() -> Visited {
        Visited::default()
    }

    /// The city of the visit to `log_id`, as far as its seals prove, or
    /// why its proven records would not fold.
    pub fn city(&mut self, agora: &Agora, log_id: [u8; 16]) -> Result<Option<&City>, LogError> {
        let Some((_, visit, _)) = agora.visits.get(&log_id) else { return Ok(None) };
        let proven = visit.proven();
        let fresh =
            !matches!(&self.shown, Some((id, len, _)) if *id == log_id && *len == proven.len());
        if fresh {
            let mut tape = Tape::new(City::new(), 0);
            tape.catch_up(proven)?;
            self.shown = Some((log_id, proven.len(), tape));
        }
        Ok(self.shown.as_ref().map(|(_, _, t)| t.head()))
    }
}
