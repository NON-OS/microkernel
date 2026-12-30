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

pub(super) const SERVICE_INBOX: u64 = 0;
pub(super) const RECV_TIMEOUT_MS: u64 = 250;
/// The kernel looks once and does not wait (its NO_WAIT).
pub(super) const RECV_NO_WAIT: u64 = u64::MAX;
/// The idle wait while the compositor is owed a restack (state/restack.rs).
pub(super) const OWED_RECV_TIMEOUT_MS: u64 = 50;
pub(super) const SWEEP_INTERVAL_TICKS: u32 = 4;
