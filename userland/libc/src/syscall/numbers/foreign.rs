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

//! Hosting code the kernel does not verify. Every one of these is gated on
//! the `ForeignExec` capability, which one capsule holds.

use super::tag::tag4;

pub(crate) const N_MK_FOREIGN_SPAWN: i64 = tag4(b"MFSP");
pub(crate) const N_MK_FOREIGN_START: i64 = tag4(b"MFST");
pub(crate) const N_MK_FOREIGN_WAIT: i64 = tag4(b"MFWT");
pub(crate) const N_MK_FOREIGN_REPLY: i64 = tag4(b"MFRP");
pub(crate) const N_MK_FOREIGN_CONTEXT: i64 = tag4(b"MFCX");
pub(crate) const N_MK_FOREIGN_SIGNAL: i64 = tag4(b"MFSG");
pub(crate) const N_MK_FOREIGN_INTERRUPT: i64 = tag4(b"MFIN");
pub(crate) const N_MK_THREAD_REDIRECT: i64 = tag4(b"MTRD");
pub(crate) const N_MK_PEER_MAP: i64 = tag4(b"MPMP");
pub(crate) const N_MK_PEER_COPY: i64 = tag4(b"MPCP");
pub(crate) const N_MK_PEER_PROTECT: i64 = tag4(b"MPPT");
pub(crate) const N_MK_PEER_READ_ROWS: i64 = tag4(b"MPRR");
pub(crate) const N_MK_PEER_PIN: i64 = tag4(b"MPPN");
pub(crate) const N_MK_PEER_UNPIN: i64 = tag4(b"MPUP");
pub(crate) const N_MK_FOREIGN_THREAD: i64 = tag4(b"MFTH");
pub(crate) const N_MK_PEER_TLS: i64 = tag4(b"MPTL");
pub(crate) const N_MK_FOREIGN_FORK: i64 = tag4(b"MFFK");
pub(crate) const N_MK_PEER_UNMAP: i64 = tag4(b"MPUN");
pub(crate) const N_MK_FOREIGN_EXEC: i64 = tag4(b"MFEX");
pub(crate) const N_MK_FAMILY_FACT: i64 = tag4(b"MFAF");
pub(crate) const N_MK_SERVE_ONE: i64 = tag4(b"MSRV");
pub(crate) const N_MK_SEAL_READ: i64 = tag4(b"MSLR");
pub(crate) const N_MK_SEAL_PEEK: i64 = tag4(b"MSLP");
pub(crate) const N_MK_SEAL_DROP: i64 = tag4(b"MSLD");
pub(crate) const N_MK_SEAL_NOTE: i64 = tag4(b"MSNT");
pub(crate) const N_MK_PROVE_JOB: i64 = tag4(b"MPJB");
pub(crate) const N_MK_LOCAL_SIGN: i64 = tag4(b"MLSG");
pub(crate) const N_MK_DEV_GRANT: i64 = tag4(b"MDGR");
pub(crate) const N_MK_LOCAL_VERIFY: i64 = tag4(b"MLVF");
pub(crate) const N_MK_APP_INSTALL: i64 = tag4(b"MAIN");
pub(crate) const N_MK_DEV_ROOT_LOCAL: i64 = tag4(b"MDRO");
pub(crate) const N_MK_LOCAL_CONSENT: i64 = tag4(b"MLCG");
pub(crate) const N_MK_LOCAL_RESTORE: i64 = tag4(b"MLCR");
pub(crate) const N_MK_TPM_OWNER: i64 = tag4(b"MTOW");
pub(crate) const N_MK_WORKBENCH_OF: i64 = tag4(b"MWBO");
pub(crate) const N_MK_WORKBENCH_CONSENT: i64 = tag4(b"MWBC");
pub(crate) const N_MK_APP_LAUNCH: i64 = tag4(b"MAPL");
pub(crate) const N_MK_APP_INSTALL_STATUS: i64 = tag4(b"MAIS");
pub(crate) const N_MK_APP_UNINSTALL: i64 = tag4(b"MAUN");
pub(crate) const N_MK_DEV_ROOT_CONFIRM: i64 = tag4(b"MDRC");
