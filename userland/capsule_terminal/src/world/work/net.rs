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
//! The anonymity network for the antenna's beacon: net.nym is asked every
//! few seconds, as the signboard asks, whether its client holds a gateway;
//! and the scene's inputs take this with the jobs and apps the work holds.

use nonos_scene::Inputs;

use super::Work;
use crate::world::panel::nets::{ask, NYM};

/// How often net.nym is asked, in ms.
const NET_MS: i64 = 5_000;

impl Work {
    /// Ask net.nym if it is time, and set the scene's inputs from the work:
    /// jobs running, apps open, and the network as 0 its client not
    /// answering, 1 up with no gateway, 2 holding one.
    pub fn poll_net(&mut self, now_ms: i64, inputs: &mut Inputs) {
        if self.net.1.is_none_or(|at| now_ms - at >= NET_MS) {
            let state = match ask(NYM) {
                Ok(b) if b[..4] == [0, 0, 0, 0] => 1,
                Ok(_) => 2,
                Err(_) => 0,
            };
            if state != self.net.0 || self.net.1.is_none() {
                super::note::net(state);
            }
            self.net = (state, Some(now_ms));
        }
        (inputs.jobs, inputs.apps, inputs.net) = (self.running, self.apps, self.net.0);
    }
}
