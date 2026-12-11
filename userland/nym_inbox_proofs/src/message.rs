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
//! net.nym message layer: fragments, padding, the repliable shape, and
//! reading the data of a message.

#[path = "../../capsule_net_nym/src/message/fragment.rs"]
pub mod fragment;
#[path = "../../capsule_net_nym/src/message/fragment_parse.rs"]
pub mod fragment_parse;
#[path = "../../capsule_net_nym/src/message/plaintext.rs"]
pub mod plaintext;
#[path = "../../capsule_net_nym/src/message/prepare.rs"]
pub mod prepare;
#[path = "../../capsule_net_nym/src/message/read.rs"]
pub mod read;
#[path = "../../capsule_net_nym/src/message/repliable.rs"]
pub mod repliable;
#[path = "../../capsule_net_nym/src/message/types.rs"]
pub mod types;

pub use fragment_parse::parse;
pub use plaintext::{ACK_OVERHEAD, FRAGMENT_PER_PACKET, PLAINTEXT_PER_PACKET};
pub use prepare::prepare_built;
pub use read::data_of;
pub use repliable::{repliable_data, unpad};
