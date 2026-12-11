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

//! `REPLY_INBOX`: the reply endpoint name of the entropy capsule, distinct from
//! the other capsules' inboxes so replies cannot cross-route.

// 0x1_0000_0003 = 4294967299. Distinct from ramfs/keyring/crypto/vfs
// reply inboxes. The replies land of the capsule here; ask::poll drains it.
pub(crate) const REPLY_INBOX: &str = "endpoint.4294967299";
