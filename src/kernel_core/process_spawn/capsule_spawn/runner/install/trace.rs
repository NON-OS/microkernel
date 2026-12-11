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

pub(super) fn trace(name: &str, label: &[u8]) {
    let traced = matches!(name, "clipboard" | "login" | "toolkit" | "driver.virtio_net0");
    if !traced && !crate::services::registry::displays::DISPLAYS.contains(&name) {
        return;
    }
    let mut l = crate::sys::serial::Line::new();
    l.str(b"[SPAWN] ").str(name.as_bytes()).str(b" ").str(label).end();
}

/// Mark that `name` endpoint collided with one already registered.
pub(super) fn collided(name: &str) -> super::super::super::spec::SpawnError {
    crate::sys::bench::mark_named(b"capsule_endpoint_collision", name.as_bytes());
    super::super::super::spec::SpawnError::EndpointCollision
}

/// `name` endpoint was not registered, said by its cause. A refusal for
/// capabilities names what the endpoint asks and what the capsule lacks: it
/// was logged as a collision, and a crypto capsule refused for want of Crypto
/// read as a name taken twice (NKA-2026-142).
pub(super) fn refused(
    name: &str,
    why: crate::services::registry::RegError,
    asked: u64,
    held: u64,
) -> super::super::super::spec::SpawnError {
    use crate::services::registry::RegError;
    match why {
        RegError::PermissionDenied => {
            crate::sys::bench::mark_named(b"capsule_endpoint_unheld", name.as_bytes());
            let mut l = crate::sys::serial::Line::new();
            l.str(b"[SPAWN] ").str(name.as_bytes()).str(b": its endpoint asks caps 0x").hex(asked);
            l.str(b"; the capsule holds 0x").hex(held).str(b", missing 0x").hex(asked & !held).end();
            super::super::super::spec::SpawnError::EndpointCollision
        }
        RegError::Full => {
            crate::sys::bench::mark_named(b"capsule_endpoint_full", name.as_bytes());
            super::super::super::spec::SpawnError::EndpointCollision
        }
        RegError::Exists | RegError::NotFound => collided(name),
    }
}
