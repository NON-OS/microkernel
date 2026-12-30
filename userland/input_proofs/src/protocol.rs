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

//! The router's delivery frame, at the `crate::protocol` path its delivery
//! step names it by.

#[path = "../../capsule_input_router/src/protocol/delivery.rs"]
mod delivery;

pub use delivery::{
    encode_delivery, DELIVERY_LEN, NOTICE_IDLE_LOCK, NOTICE_KEYS_GIVEN_UP, NOTICE_KIND,
    NOTICE_UNPROVEN,
};
