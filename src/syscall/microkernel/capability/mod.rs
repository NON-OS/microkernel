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

//! `MkCap*` syscall surface. The handlers operate on `pcb.caps_bits`
//! through `process::caps`; there is no parallel per-pid capability
//! table here. Internal kernel callers that need to read or mutate a
//! the capability mask of the process reach `process::caps` directly, not this
//! module.

mod args;
mod check_gate;
mod decide;
mod endpoint;
mod errno_of;
mod grant_rule;
mod handlers;
mod heard;
mod heard_table;
mod kept_out;
mod message;
mod objects;
mod refusal;
mod revoke_target;

pub use endpoint::{
    sys_ep_call, sys_ep_receive, sys_ep_reply_receive, sys_ep_send, sys_ntf_signal, sys_ntf_wait,
    sys_obj_new,
};
pub use handlers::{sys_cap_check, sys_cap_grant, sys_cap_revoke};
pub(crate) use heard_table::{forget as forget_heard, note as note_heard};
pub use objects::{
    sys_obj_copy, sys_obj_delete, sys_obj_identify, sys_obj_mint, sys_obj_move, sys_obj_revoke,
};
