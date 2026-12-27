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
use super::tag::tag4;

pub(crate) const N_MK_MMAP: i64 = tag4(b"MMAP");
pub(crate) const N_MK_CAPSULE_LOAD: i64 = tag4(b"MCLD");
pub(crate) const N_MK_CAPSULE_VERIFY: i64 = tag4(b"MCVF");
pub(crate) const N_MK_PROC_SPAWN: i64 = tag4(b"MSPN");
pub(crate) const N_MK_FILE_ROOT: i64 = tag4(b"MFRT");
pub(crate) const N_MK_EXIT: i64 = tag4(b"MEXT");
pub(crate) const N_MK_PID_ALIVE: i64 = tag4(b"MPAL");
pub(crate) const N_MK_GETPID: i64 = tag4(b"MGPD");
/// MkThreadGroup(pid): the thread group `pid` belongs to; reads no address.
pub(crate) const N_MK_THREAD_GROUP: i64 = tag4(b"MTGR");
pub(crate) const N_MK_ARGS: i64 = tag4(b"MKAR");
pub(crate) const N_MK_YIELD: i64 = tag4(b"MYLD");
pub(crate) const N_MK_TIME_MILLIS: i64 = tag4(b"MTMS");
/// The monotonic clock. There is no "MUPT" syscall in the kernel and never
/// was: a call to it returned ENOSYS, so every bound built on this wrapper
/// compared a constant negative against a deadline and never fired.
pub(crate) const N_MK_TIME_MONOTONIC: i64 = tag4(b"MMON");
pub(crate) const N_MK_CLOCK_PAGE: i64 = tag4(b"MCPG");
pub(crate) const N_MK_TIME_ADJUST: i64 = tag4(b"MTAD");
pub(crate) const N_MK_TIME_RTC: i64 = tag4(b"MTRT");
pub(crate) const N_MK_BATTERY_STATUS: i64 = tag4(b"MBAT");
pub(crate) const N_MK_PROC_STAT: i64 = tag4(b"MPST");
pub(crate) const N_MK_PROC_OUTPUT: i64 = tag4(b"MOUT");
pub(crate) const N_MK_ATTEST_STATUS: i64 = tag4(b"MAST");
pub(crate) const N_MK_ATTEST_DOC: i64 = tag4(b"MADC");
pub(crate) const N_MK_FUTEX_WAIT: i64 = tag4(b"MFTW");
pub(crate) const N_MK_ATTEST_ENTRIES: i64 = tag4(b"MAEN");
pub(crate) const N_MK_LOG_TAIL: i64 = tag4(b"MLOG");
pub(crate) const N_MK_BOOT_CENSUS: i64 = tag4(b"MCEN");
pub(crate) const N_MK_ATTEST_POLICY: i64 = tag4(b"MAPY");
pub(crate) const N_MK_BOOT_AGGREGATE: i64 = tag4(b"MBAG");
pub(crate) const N_MK_BOOT_ATTEST: i64 = tag4(b"MBTA");
pub(crate) const N_MK_BOOT_FACTS: i64 = tag4(b"MBFC");
pub(crate) const N_MK_DEVICE_SECRET: i64 = tag4(b"MDVS");
pub(crate) const N_MK_BOOT_SLOTS: i64 = tag4(b"MBSL");
pub(crate) const N_MK_ENROLL: i64 = tag4(b"MENR");
pub(crate) const N_MK_INSTALL_SOURCE: i64 = tag4(b"MISR");
pub(crate) const N_MK_CAP_CHECK: i64 = tag4(b"MCCK");
pub(crate) const N_OBJ_COPY: i64 = tag4(b"KCPY");
pub(crate) const N_OBJ_MINT: i64 = tag4(b"KMNT");
pub(crate) const N_OBJ_MOVE: i64 = tag4(b"KMOV");
pub(crate) const N_OBJ_DELETE: i64 = tag4(b"KDEL");
pub(crate) const N_OBJ_REVOKE: i64 = tag4(b"KRVK");
pub(crate) const N_OBJ_IDENTIFY: i64 = tag4(b"KIDN");
pub(crate) const N_OBJ_NEW: i64 = tag4(b"KNEW");
pub(crate) const N_EP_SEND: i64 = tag4(b"KSND");
pub(crate) const N_EP_CALL: i64 = tag4(b"KCAL");
pub(crate) const N_EP_RECEIVE: i64 = tag4(b"KRCV");
pub(crate) const N_EP_REPLY_RECEIVE: i64 = tag4(b"KRPY");
pub(crate) const N_NTF_SIGNAL: i64 = tag4(b"KSIG");
pub(crate) const N_NTF_WAIT: i64 = tag4(b"KWAI");
pub(crate) const N_MK_CAP_GRANT: i64 = tag4(b"MCGT");
pub(crate) const N_MK_CAP_REVOKE: i64 = tag4(b"MCRV");
pub(crate) const N_MK_SPAWN_INSTANCE: i64 = tag4(b"MSPI");
pub(crate) const N_MK_TOOL_RUN: i64 = tag4(b"MTRN");
pub(crate) const N_MK_CAPS_OF: i64 = tag4(b"MCOF");
pub(crate) const N_MK_TTY_SET: i64 = tag4(b"MTTY");
pub(crate) const N_MK_TTY_QUERY: i64 = tag4(b"MTTQ");
pub(crate) const N_MK_WAIT: i64 = tag4(b"MWAT");
pub(crate) const N_MK_KILL: i64 = tag4(b"MKIL");
pub(crate) const N_MK_JOB: i64 = tag4(b"MJOB");
pub(crate) const N_MK_PROC_INPUT: i64 = tag4(b"MPIN");
pub(crate) const N_MK_STDIN_READ: i64 = tag4(b"MSRD");
pub(crate) const N_MK_THREAD_SPAWN: i64 = tag4(b"MTSP");
pub(crate) const N_MK_THREAD_NAME: i64 = tag4(b"MTNM");
pub(crate) const N_MK_TPM_VENDOR: i64 = tag4(b"MTPV");
pub(crate) const N_MK_SEND_CONSENT_ASK: i64 = tag4(b"MSCA");
pub(crate) const N_MK_SEND_CONSENT_REDEEM: i64 = tag4(b"MSCR");
pub(crate) const N_MK_SEND_CONSENT_TAKE: i64 = tag4(b"MSCT");
