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

//! The boot chain marks and the route the policy store chose.

use super::super::session::{Boot, Mark};
use crate::about::data::verify::{recorded, Verdict};
use nonos_route_choice::How;

pub(super) fn boot() -> Boot {
    let mark = |v: Verdict| match v {
        Verdict::Holds => Mark::Holds,
        Verdict::Broken => Mark::Broken,
        Verdict::Unknown => Mark::Unknown,
    };
    match recorded() {
        Some(r) => Boot {
            signature: mark(r.kernel_signature),
            attestation: mark(r.attestation),
            proof: mark(r.proof),
        },
        None => Boot { signature: Mark::Unknown, attestation: Mark::Unknown, proof: Mark::Unknown },
    }
}

/// The route the person chose, as nonos_route_choice reads and maps it;
/// None when the store did not answer.
pub(super) fn chosen_route() -> Option<u8> {
    let chosen = nonos_route_choice::read();
    (chosen.how != How::Unread).then(|| chosen.choice.byte())
}
