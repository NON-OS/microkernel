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

//! Spawn an extra instance of an already-embedded, attested app capsule so it
//! gets its own compositor window. Every instance reuses the same signed ELF,
//! certificate, manifest and attestation as the boot instance; only the service
//! and reply endpoint differ, and each such endpoint is declared in the signed
//! manifest, so nothing here bypasses signing. The endpoint set is a static
//! table matching the manifest's instance endpoints; the verified spawn path
//! still re-checks that each is declared (endpoint drift) before registering it.

mod spawn;

pub(crate) use spawn::spawn_next_held;
pub use spawn::{spawn_next, InstanceEndpoint, InstanceSpawn};
