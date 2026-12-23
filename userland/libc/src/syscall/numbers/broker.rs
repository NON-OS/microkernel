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

pub(crate) const N_MK_DEVICE_LIST: i64 = tag4(b"MDLS");
pub(crate) const N_MK_DEVICE_CLAIM: i64 = tag4(b"MDCL");
pub(crate) const N_MK_DEVICE_RELEASE: i64 = tag4(b"MDRL");
pub(crate) const N_MK_BOOT_FRAMEBUFFER: i64 = tag4(b"MBFB");
pub(crate) const N_MK_CONSENT_BAND: i64 = tag4(b"MCBD");
pub(crate) const N_MK_APPLE_HID_READ: i64 = tag4(b"MAHR");
pub(crate) const N_MK_MMIO_MAP: i64 = tag4(b"MMMP");
pub(crate) const N_MK_MMIO_UNMAP: i64 = tag4(b"MMUM");
pub(crate) const N_MK_IRQ_BIND: i64 = tag4(b"MIRB");
pub(crate) const N_MK_IRQ_UNBIND: i64 = tag4(b"MIRU");
pub(crate) const N_MK_IRQ_ACK: i64 = tag4(b"MIRA");
pub(crate) const N_MK_IRQ_POLL: i64 = tag4(b"MIRP");
pub(crate) const N_MK_IRQ_WAIT: i64 = tag4(b"MIRW");
pub(crate) const N_MK_DMA_MAP: i64 = tag4(b"MDMM");
pub(crate) const N_MK_DMA_UNMAP: i64 = tag4(b"MDMU");
pub(crate) const N_MK_DMA_IMPORT_SURFACE: i64 = tag4(b"MDIS");
pub(crate) const N_MK_DMA_UNIMPORT_SURFACE: i64 = tag4(b"MDUS");
pub(crate) const N_MK_PIO_GRANT: i64 = tag4(b"MPGT");
pub(crate) const N_MK_PIO_READ: i64 = tag4(b"MPRD");
pub(crate) const N_MK_PIO_WRITE: i64 = tag4(b"MPWR");
pub(crate) const N_MK_PIO_RELEASE: i64 = tag4(b"MPRL");
pub(crate) const N_MK_HV_BACKDOOR: i64 = tag4(b"MHVB");
pub(crate) const N_MK_HV_POST: i64 = tag4(b"MHVP");
pub(crate) const N_MK_HV_RECV: i64 = tag4(b"MHVR");
pub(crate) const N_MK_HV_EVENTS: i64 = tag4(b"MHVE");
pub(crate) const N_MK_HV_SIGNAL: i64 = tag4(b"MHVS");
pub(crate) const N_MK_HV_CHANNEL: i64 = tag4(b"MHVC");
pub(crate) const N_MK_DEBUG: i64 = tag4(b"MDBG");
pub(crate) const N_MK_STORE_WRITE: i64 = tag4(b"MSWR");
pub(crate) const N_MK_STORE_READ: i64 = tag4(b"MSRR");
pub(crate) const N_MK_KEEPING: i64 = tag4(b"MKEP");
pub(crate) const N_MK_DATA_IMPORT: i64 = tag4(b"MDIM");
pub(crate) const N_MK_DATA_STAT: i64 = tag4(b"MDST");
pub(crate) const N_MK_DATA_READ: i64 = tag4(b"MDRD");
pub(crate) const N_MK_DATA_IMPORT_READ: i64 = tag4(b"MDIR");
pub(crate) const N_MK_DRIVE_READ: i64 = tag4(b"MDVR");
pub(crate) const N_MK_DRIVE_PROOF: i64 = tag4(b"MDVP");
pub(crate) const N_MK_TOOLCHAIN_LIST: i64 = tag4(b"MTCL");
pub(crate) const N_MK_TOOLCHAIN_READ: i64 = tag4(b"MTCR");
pub(crate) const N_MK_DATA_PASSPHRASE: i64 = tag4(b"MDPW");
pub(crate) const N_MK_DATA_HANDOVER: i64 = tag4(b"MDHO");
pub(crate) const N_MK_DATA_FEED_BEGIN: i64 = tag4(b"MDFB");
pub(crate) const N_MK_DATA_FEED: i64 = tag4(b"MDFD");
pub(crate) const N_MK_DATA_REMOVE: i64 = tag4(b"MDRM");
pub(crate) const N_MK_USER_OBJ_PUT: i64 = tag4(b"MUOP");
pub(crate) const N_MK_USER_OBJ_READ: i64 = tag4(b"MUOR");
pub(crate) const N_MK_USER_OBJ_SIZE: i64 = tag4(b"MUOS");
pub(crate) const N_MK_USER_OBJ_DROP: i64 = tag4(b"MUOD");
pub(crate) const N_MK_PRIVATE_WRITE: i64 = tag4(b"MPVW");
pub(crate) const N_MK_PCI_CONFIG_READ: i64 = tag4(b"MPCR");
pub(crate) const N_MK_PCI_CONFIG_WRITE: i64 = tag4(b"MPCW");
