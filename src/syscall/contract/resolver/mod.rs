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

//! The syscall capability resolver: token, session, ASID, epoch and
//! allowlist checks run in order by `resolve`.

mod check_asid;
mod check_epoch;
mod check_session;
mod check_syscall;
mod check_token;
mod context;
mod error;
mod resolve;

pub(super) use context::ResolveContext;
pub(super) use resolve::resolve;
