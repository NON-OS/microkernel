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

//! The request and its reply, and the refusal codes of the meter accounting,
//! from capsule_payment/src/server, named as its mod.rs names them.

#[path = "../../../capsule_payment/src/server/call.rs"]
mod call;
#[path = "../../../capsule_payment/src/server/status.rs"]
mod status;

pub(crate) use call::Call;
pub(crate) use status::status_of;
