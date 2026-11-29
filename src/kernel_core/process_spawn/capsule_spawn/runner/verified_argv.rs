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

//! A verified spawn whose process holds `argv` from its first instruction:
//! they are set inside the spawn, before the process is queued to run
//! (install/admit.rs), never after it returns.

use alloc::string::String;
use alloc::vec::Vec;

use super::super::spec::{CapsuleSpecVerified, SpawnError};
use super::verified::spawn_verified_as;
use crate::security::nonos_trust_anchor::NonosTrustAnchorPolicy;

pub fn spawn_verified_with_argv(
    spec: &CapsuleSpecVerified<'_>,
    trust_anchor: &NonosTrustAnchorPolicy,
    now_ms: Option<u64>,
    argv: Vec<String>,
) -> Result<u32, SpawnError> {
    spawn_verified_as(spec, trust_anchor, now_ms, None, Some(argv), crate::process::stdio_route::Routes::DEFAULT)
}
