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

//! nonos_route_choice over the policy store of the scene: the mapping is the
//! one that ships, the round trip is the shim's.

use nonos_libc::ipc_call;
use nonos_libc::slice::service::service_lookup_into;
use nonos_policy_proto::{Field, Header, HDR_LEN, KIND_U8, OP_GET, POLICY_SERVICE_NAME};

#[path = "../../../route_choice/src/app.rs"]
pub mod app;
#[path = "../../../route_choice/src/choice.rs"]
pub mod choice;

pub use app::choice_for;
pub use choice::{choice, Choice, Chosen, How};

pub fn read() -> Chosen {
    choice(stored())
}

fn stored() -> Option<u8> {
    let mut port = 0u32;
    if service_lookup_into(POLICY_SERVICE_NAME, Some(&mut port), None) != 0 {
        return None;
    }
    let (mut ask, mut reply) = ([0u8; HDR_LEN], [0u8; HDR_LEN + 1]);
    let field = Field::NetworkRoute as u32;
    Header { op: OP_GET, field, kind: KIND_U8, status: 0, payload_len: 0 }.encode(&mut ask);
    (ipc_call(u64::from(port), &ask, &mut reply, 200) == reply.len() as i64).then(|| reply[HDR_LEN])
}
