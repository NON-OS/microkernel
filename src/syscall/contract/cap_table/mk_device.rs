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

//! The driver broker, the store and data volume, and foreign code.

use crate::capabilities::CapabilityToken;
use crate::syscall::numbers::SyscallNumber;

pub(super) fn check(caps: &CapabilityToken, number: SyscallNumber) -> Option<bool> {
    Some(match number {
        SyscallNumber::MkDeviceList => caps.can_device_enum(),
        SyscallNumber::MkDeviceClaim | SyscallNumber::MkDeviceRelease => caps.can_driver(),
        SyscallNumber::MkMmioMap | SyscallNumber::MkMmioUnmap => caps.can_mmio(),
        SyscallNumber::MkIrqBind
        | SyscallNumber::MkIrqUnbind
        | SyscallNumber::MkIrqAck
        | SyscallNumber::MkIrqPoll => caps.can_irq(),
        SyscallNumber::MkIrqWait => caps.can_irq(),
        SyscallNumber::MkDmaMap | SyscallNumber::MkDmaUnmap => caps.can_dma(),
        // A device reading the surface of another capsule: the DMA of the driver right
        // and the surface right its attach already took.
        SyscallNumber::MkDmaImportSurface | SyscallNumber::MkDmaUnimportSurface => {
            caps.can_dma() && caps.can_surface_map()
        }
        SyscallNumber::MkPciConfigRead | SyscallNumber::MkPciConfigWrite => caps.can_driver(),
        SyscallNumber::MkPioGrant
        | SyscallNumber::MkPioRead
        | SyscallNumber::MkPioWrite
        | SyscallNumber::MkPioRelease
        | SyscallNumber::MkHvBackdoor => caps.can_pio(),

        SyscallNumber::MkDebug => caps.can_debug(),
        SyscallNumber::MkStdoutWrite | SyscallNumber::MkPrivateWrite => caps.can_ipc(),
        SyscallNumber::MkStderrWrite => caps.can_ipc(),
        SyscallNumber::MkStoreWrite | SyscallNumber::MkStoreRead => caps.can_store_write(),
        /* A direct read has the drive write the surface of the caller from the
         * disk plan: it asks what an import asks. */
        SyscallNumber::MkDataImport
        | SyscallNumber::MkDataImportRead
        | SyscallNumber::MkDataPassphrase
        | SyscallNumber::MkDataHandover => caps.can_store_write() && caps.can_open_files(),
        SyscallNumber::MkDataStat | SyscallNumber::MkDataRead => caps.can_open_files(),
        /* The right of Either drive; the handler holds each role to its own. */
        SyscallNumber::MkDriveRead => caps.can_drive_read(),
        /* The packages drive only: a file of it proved for a loader, which
         * holds ForeignExec and no right to read the drive; the answer is a
         * digest of bytes the caller already holds. */
        SyscallNumber::MkDriveProof => caps.can_drive_proof(),
        SyscallNumber::MkDataFeedBegin
        | SyscallNumber::MkDataFeed
        | SyscallNumber::MkDataRemove => caps.can_stream_import(),
        /* The person files' objects: the user-files broker alone. */
        SyscallNumber::MkUserObjPut
        | SyscallNumber::MkUserObjRead
        | SyscallNumber::MkUserObjSize
        | SyscallNumber::MkUserObjDrop => caps.can_user_files(),

        /*
         * Hosting unverified code is one right: every call that touches a
         * guest, creating it, building its address space, answering for it.
         */
        SyscallNumber::MkForeignSpawn
        | SyscallNumber::MkForeignStart
        | SyscallNumber::MkForeignWait
        | SyscallNumber::MkForeignReply
        | SyscallNumber::MkForeignContext
        | SyscallNumber::MkForeignSignal
        | SyscallNumber::MkForeignInterrupt
        | SyscallNumber::MkPeerMap
        | SyscallNumber::MkPeerCopy
        | SyscallNumber::MkPeerProtect
        | SyscallNumber::MkPeerReadRows
        | SyscallNumber::MkForeignThread
        | SyscallNumber::MkPeerTls
        | SyscallNumber::MkForeignFork
        | SyscallNumber::MkPeerUnmap
        | SyscallNumber::MkForeignExec => caps.can_foreign_exec(),
        /* A thread of the process of the caller sent to the handler the
         * process set (adr/0002-thread-redirect.md); optional. */
        SyscallNumber::MkThreadRedirect => caps.can_thread_redirect(),
        /*
         * A pin makes a surface of the pages of a guest: both rights, as either
         * alone hosts no guest or makes no surface.
         */
        SyscallNumber::MkPeerPin | SyscallNumber::MkPeerUnpin => {
            caps.can_foreign_exec() && caps.can_surface_create()
        }
        /* Its handler admits only the Linux run the SERVES pair of the role. */
        SyscallNumber::MkServeOne => caps.can_foreign_exec(),
        // Retired (microkernel/retired.rs): EINVAL to every caller, so no
        // gate answers first.
        SyscallNumber::MkLinuxRunNet => caps.is_valid(),

        _ => return None,
    })
}
