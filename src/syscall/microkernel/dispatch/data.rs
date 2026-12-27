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

//! Routes the data volume, drive, user object, private write, boot attest
//! and device proof system calls to their handlers.

use super::args::Args;
use crate::syscall::microkernel::boot_attest::{
    sys_boot_aggregate, sys_boot_attest, sys_boot_facts,
};
use crate::syscall::microkernel::data::{
    sys_data_feed, sys_data_feed_begin, sys_data_handover, sys_data_import, sys_data_import_read,
    sys_data_passphrase, sys_data_read, sys_data_remove, sys_data_stat, sys_user_obj_drop,
    sys_user_obj_put, sys_user_obj_read, sys_user_obj_size,
};
use crate::syscall::microkernel::device_proof::{sys_boot_slots, sys_device_secret, sys_enroll};
use crate::syscall::microkernel::keeping::sys_keeping;
use crate::syscall::microkernel::numbers::*;
use crate::syscall::microkernel::private_write::sys_private_write;

pub(super) fn handle(nr: u64, a: Args) -> Option<i64> {
    Some(match nr {
        SYS_DATA_IMPORT => sys_data_import(a.a0, a.a1, a.a2, a.a3),
        SYS_DATA_STAT => sys_data_stat(a.a0, a.a1),
        SYS_DATA_READ => sys_data_read(a.a0, a.a1, a.a2, a.a3, a.a4, a.a5),
        SYS_DATA_IMPORT_READ => sys_data_import_read(a.a0, a.a1, a.a2, a.a3),
        SYS_DRIVE_READ => {
            crate::syscall::microkernel::drive_read::sys_drive_read(a.a0, a.a1, a.a2, a.a3)
        }
        SYS_DRIVE_PROOF => crate::syscall::microkernel::drive_proof::sys_drive_proof(
            a.a0, a.a1, a.a2, a.a3, a.a4, a.a5,
        ),
        SYS_DATA_PASSPHRASE => sys_data_passphrase(a.a0, a.a1, a.a2),
        SYS_DATA_HANDOVER => sys_data_handover(),
        SYS_DATA_FEED_BEGIN => sys_data_feed_begin(a.a0, a.a1, a.a2, a.a3, a.a4),
        SYS_DATA_FEED => sys_data_feed(a.a0, a.a1, a.a2),
        SYS_DATA_REMOVE => sys_data_remove(a.a0, a.a1),
        SYS_USER_OBJ_PUT => sys_user_obj_put(a.a0, a.a1, a.a2),
        SYS_USER_OBJ_READ => sys_user_obj_read(a.a0, a.a1, a.a2, a.a3),
        SYS_USER_OBJ_SIZE => sys_user_obj_size(a.a0),
        SYS_USER_OBJ_DROP => sys_user_obj_drop(a.a0),
        SYS_PRIVATE_WRITE => sys_private_write(a.a0, a.a1),
        SYS_DEVICE_SECRET => sys_device_secret(a.a0, a.a1),
        SYS_BOOT_ATTEST => sys_boot_attest(a.a0, a.a1),
        SYS_BOOT_AGGREGATE => sys_boot_aggregate(a.a0, a.a1),
        SYS_BOOT_FACTS => sys_boot_facts(a.a0, a.a1, a.a2),
        SYS_BOOT_SLOTS => sys_boot_slots(a.a0, a.a1),
        SYS_ENROLL => sys_enroll(a.a0, a.a1, a.a2, a.a3, a.a4, a.a5),
        SYS_KEEPING => sys_keeping(a.a0),
        _ => return None,
    })
}
