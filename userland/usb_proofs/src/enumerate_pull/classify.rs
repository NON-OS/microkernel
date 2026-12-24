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

//! The descriptor reads and the SET_CONFIGURATION the driver's classify
//! makes, as controller calls the pulled device fails: the configuration
//! header, the whole configuration, then SET_CONFIGURATION. A device that
//! answers all three is bound as a keyboard on its one interrupt endpoint.

use crate::descriptors::HidKind;
use crate::endpoints::ep;
use crate::orchestrator::place::Place;
use crate::xhci::plug::step;

use super::devices::Devices;
use super::types::Outcome;

/// The controller calls a device answers before it is bound.
pub const CALLS: usize = 3;

pub(super) fn classify(_xhci_port: u32, slot: u8, place: Place, devs: &mut Devices) -> Outcome {
    for _ in 0..CALLS {
        if step().is_err() {
            return Outcome::Failed;
        }
    }
    devs.eps.push(ep(place.root_port, slot, 3, HidKind::Keyboard));
    Outcome::Bound
}
