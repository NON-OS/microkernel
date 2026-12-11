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

//! the sent ledger of net.l2, without the one static the capsule keeps it in:
//! what a frame is read as, how frames are counted, and the page a reader
//! is sent.

#[path = "../../capsule_net_l2/src/sent/flow.rs"]
pub mod flow;
#[path = "../../capsule_net_l2/src/sent/ledger.rs"]
pub mod ledger;
#[path = "../../capsule_net_l2/src/sent/wire.rs"]
pub mod wire;
