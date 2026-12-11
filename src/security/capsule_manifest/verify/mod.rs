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

//! `verify_with_publisher`: decodes a manifest and checks certificate
//! binding, namespace, cap ceiling, publisher signatures, payload hash,
//! target triple, endpoints and grant, then derives the capsule id.

mod caps;
mod caps_bits;
mod capsule_id;
mod cert_binding;
mod dispatch;
mod endpoint_drift;
mod namespace;
mod payload;
mod publisher;
mod target_triple;

pub use endpoint_drift::DeclaredEndpoint;
pub use publisher::{verify_with_publisher, verify_with_publisher_measured};
