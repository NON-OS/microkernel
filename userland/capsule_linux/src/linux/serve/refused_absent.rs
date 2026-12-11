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

//! Calls of a feature this kernel is built without, answered ENOSYS as a
//! Linux built without that feature answers them, and calls Linux added
//! after 6.1, the release uname names, which that release answers ENOSYS.
//! Each is a decision, said as one (refused.rs).

use crate::linux::abi::errno;

pub(super) const ABSENT: &[(u64, i64, &str)] = &[
    // System V IPC: a Linux built without CONFIG_SYSVIPC.
    (29, errno::ENOSYS, "shmget: no System V shared memory; a guest shares memory by mmap"),
    (30, errno::ENOSYS, "shmat: no System V shared memory; a guest shares memory by mmap"),
    (31, errno::ENOSYS, "shmctl: no System V shared memory; a guest shares memory by mmap"),
    (67, errno::ENOSYS, "shmdt: no System V shared memory; a guest shares memory by mmap"),
    (64, errno::ENOSYS, "semget: no System V semaphores; a guest waits on a futex"),
    (65, errno::ENOSYS, "semop: no System V semaphores; a guest waits on a futex"),
    (66, errno::ENOSYS, "semctl: no System V semaphores; a guest waits on a futex"),
    (220, errno::ENOSYS, "semtimedop: no System V semaphores; a guest waits on a futex"),
    (68, errno::ENOSYS, "msgget: no System V message queues; a guest uses a pipe or a socket"),
    (69, errno::ENOSYS, "msgsnd: no System V message queues; a guest uses a pipe or a socket"),
    (70, errno::ENOSYS, "msgrcv: no System V message queues; a guest uses a pipe or a socket"),
    (71, errno::ENOSYS, "msgctl: no System V message queues; a guest uses a pipe or a socket"),
    // POSIX message queues: a Linux built without CONFIG_POSIX_MQUEUE.
    (240, errno::ENOSYS, "mq_open: no POSIX message queues; a guest uses a socket"),
    (241, errno::ENOSYS, "mq_unlink: no POSIX message queues; a guest uses a socket"),
    (242, errno::ENOSYS, "mq_timedsend: no POSIX message queues; a guest uses a socket"),
    (243, errno::ENOSYS, "mq_timedreceive: no POSIX message queues; a guest uses a socket"),
    (244, errno::ENOSYS, "mq_notify: no POSIX message queues; a guest uses a socket"),
    (245, errno::ENOSYS, "mq_getsetattr: no POSIX message queues; a guest uses a socket"),
    // Built without CONFIG_KCMP, CONFIG_SECCOMP and secretmem.
    (312, errno::ENOSYS, "kcmp: no guest compares the kernel objects of two processes"),
    (317, errno::ENOSYS, "seccomp: the box confines the family, and prctl has no seccomp mode"),
    (447, errno::ENOSYS, "memfd_secret: no memory is hidden from the kernel that maps it"),
    // Added to Linux after the release uname names.
    (451, errno::ENOSYS, "cachestat: added in Linux 6.5, after the 6.1 uname names"),
    (457, errno::ENOSYS, "statmount: added in Linux 6.8, after the 6.1 uname names"),
    (458, errno::ENOSYS, "listmount: added in Linux 6.8, after the 6.1 uname names"),
    (459, errno::ENOSYS, "lsm_get_self_attr: added in Linux 6.8, after the 6.1 uname names"),
    (460, errno::ENOSYS, "lsm_set_self_attr: added in Linux 6.8, after the 6.1 uname names"),
    (461, errno::ENOSYS, "lsm_list_modules: added in Linux 6.8, after the 6.1 uname names"),
];
