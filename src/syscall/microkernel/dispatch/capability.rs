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

use super::args::Args;
use crate::syscall::microkernel::capability::{
    sys_cap_check, sys_cap_grant, sys_cap_revoke, sys_ep_call, sys_ep_receive, sys_ep_reply_receive, sys_ep_send,
    sys_ntf_signal, sys_ntf_wait, sys_obj_copy, sys_obj_delete, sys_obj_identify, sys_obj_mint, sys_obj_move,
    sys_obj_new, sys_obj_revoke,
};
use crate::syscall::microkernel::errnos::ERRNO_INVAL;
use crate::syscall::microkernel::narrow::u32_arg;
use crate::syscall::microkernel::numbers::*;

pub(super) fn handle(nr: u64, a: Args) -> Option<i64> {
    let object = match nr {
        SYS_OBJ_COPY => Some(sys_obj_copy(a.a0, a.a1, a.a2)),
        SYS_OBJ_MINT => Some(sys_obj_mint(a.a0, a.a1, a.a2, a.a3)),
        SYS_OBJ_MOVE => Some(sys_obj_move(a.a0, a.a1)),
        SYS_OBJ_DELETE => Some(sys_obj_delete(a.a0)),
        SYS_OBJ_REVOKE => Some(sys_obj_revoke(a.a0)),
        SYS_OBJ_IDENTIFY => Some(sys_obj_identify(a.a0, a.a1)),
        SYS_OBJ_NEW => Some(sys_obj_new(a.a0, a.a1)),
        SYS_EP_SEND => Some(sys_ep_send(a.a0, a.a1, a.a2, a.a3)),
        SYS_EP_CALL => Some(sys_ep_call(a.a0, a.a1, a.a2, a.a3, a.a4, a.a5)),
        SYS_EP_RECEIVE => Some(sys_ep_receive(a.a0, a.a1, a.a2, a.a3, a.a4)),
        SYS_EP_REPLY_RECEIVE => Some(sys_ep_reply_receive(a.a0, a.a1, a.a2, a.a3, a.a4, a.a5)),
        SYS_NTF_SIGNAL => Some(sys_ntf_signal(a.a0, a.a1)),
        SYS_NTF_WAIT => Some(sys_ntf_wait(a.a0, a.a1, a.a2)),
        _ => None,
    };
    if object.is_some() {
        return object;
    }
    let call: fn(u32, u64) -> i64 = match nr {
        SYS_CAP_GRANT => sys_cap_grant,
        SYS_CAP_REVOKE => sys_cap_revoke,
        SYS_CAP_CHECK => sys_cap_check,
        _ => return None,
    };
    // The target pid is refused, not truncated onto another process.
    Some(u32_arg(a.a0).map_or(ERRNO_INVAL, |pid| call(pid, a.a1)))
}
