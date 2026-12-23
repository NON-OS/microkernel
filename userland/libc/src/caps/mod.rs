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

//! The capability syscalls, which every capsule is governed by and none could
//! call.
//!
//! Every syscall this kernel dispatches is checked against the mask of the caller,
//! and the mask itself was invisible to the process holding it: the three
//! calls that ask about, extend and withdraw authority were implemented in the
//! kernel and reachable from no capsule. A program learned it lacked a
//! capability by being refused, which is the wrong time to find out.

mod call_refusal;
mod check;
mod endpoint;
mod file_root;
mod grant;
mod objects;
mod refusal_words;
mod revoke;

pub use call_refusal::{call_refusal, ObjectCall};
pub use check::mk_cap_check;
pub use endpoint::{
    ep_call, ep_receive, ep_reply, ep_reply_receive, ep_send, ntf_signal, ntf_wait, object_new,
    EpReceived, FOREVER, KIND_ENDPOINT, KIND_NOTIFICATION,
};
pub use file_root::mk_file_root;
pub use grant::mk_cap_grant;
pub use objects::{cap_copy, cap_delete, cap_identify, cap_mint, cap_move, cap_revoke};
pub use refusal_words::refusal_words;
pub use revoke::mk_cap_revoke;
