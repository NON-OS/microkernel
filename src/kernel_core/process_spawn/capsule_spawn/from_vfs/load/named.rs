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
//! What a load admits of its manifest before any digest: the endpoints, the
//! names, the caps asked within the manifest and the bound against the
//! parent, in that order. The load from the heap asks it once; a load staged
//! in frames asks it at step 6 and again at step 11 (ADR 0004, checks page).

use super::super::error::LoadError;
use super::endpoint::endpoint;
use crate::kernel_core::process_spawn::capsule_spawn::AttestedParent;
use crate::security::capsule_manifest::{CapsuleManifest, EndpointKind};

/// What step 6 admits of a manifest: the service and reply endpoints and the
/// caps asked within it and within the parent.
pub(super) struct Named<'m> {
    pub service: (&'m str, u32),
    pub reply: (&'m str, u32),
    pub requested: u64,
}

/// The endpoints, the names, the asked caps and the bound against the
/// parent of a decoded manifest, in that order: EINVAL, EPERM.
pub(super) fn named(
    manifest: &CapsuleManifest,
    requested_caps: u64,
    on_behalf_of: Option<AttestedParent>,
) -> Result<Named<'_>, LoadError> {
    let service = endpoint(manifest, EndpointKind::Service)?;
    let reply = endpoint(manifest, EndpointKind::Reply)?;
    super::names::check(service.0, reply.0, manifest.namespace_str())?;
    let requested = super::asked::within_manifest(manifest, requested_caps, service.0)?;
    super::bound::check(manifest, requested, on_behalf_of, service.0)?;
    Ok(Named { service, reply, requested })
}
