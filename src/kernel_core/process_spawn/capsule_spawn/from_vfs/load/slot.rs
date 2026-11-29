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

//! The endpoint pair a spawned child runs under. A manifest declares its
//! service and reply endpoints in order, and a program that may run more than
//! once at a time declares one pair per copy, all signed with the rest of the
//! manifest. The first pair with neither name nor port live is the child's.

use super::super::error::LoadError;
use crate::security::capsule_manifest::{CapsuleManifest, EndpointKind};
use crate::services::registry::{lookup_port, lookup_service};

pub(super) struct Slot<'a> {
    pub service: &'a str,
    pub service_port: u32,
    pub reply: &'a str,
    pub reply_port: u32,
}

pub(super) fn free(m: &CapsuleManifest) -> Result<Slot<'_>, LoadError> {
    let of = |kind| m.endpoints.iter().filter(move |e| e.kind == kind);
    let mut declared = false;
    for (s, r) in of(EndpointKind::Service).zip(of(EndpointKind::Reply)) {
        declared = true;
        let live = |name: &str, port: u32| lookup_service(name).is_some() || lookup_port(port).is_some();
        if live(s.name_str(), s.port) || live(r.name_str(), r.port) {
            continue;
        }
        return Ok(Slot {
            service: s.name_str(),
            service_port: s.port,
            reply: r.name_str(),
            reply_port: r.port,
        });
    }
    Err(if declared { LoadError::Busy } else { LoadError::Manifest })
}
