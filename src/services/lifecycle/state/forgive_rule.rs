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

//! When a watched service is forgiven its restarts. One that ran well for a
//! while since its last start and then ended is a service that fails now and
//! then, not one in a crash loop: its count starts over, so a long uptime is
//! never cut short by restarts spent days before. One that keeps ending soon
//! after it starts still uses up its restarts and is given up.

/// How long a run must last since the last start for the restarts spent
/// before it to be forgiven.
pub const RAN_WELL_MS: u64 = 600_000;

/// Whether a run of `ran_ms` since the last start forgives the restarts.
pub const fn ran_well(ran_ms: u64) -> bool {
    ran_ms >= RAN_WELL_MS
}
