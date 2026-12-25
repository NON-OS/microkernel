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

/*
 * What a caller is told when the disk plan refuses: no plan is no data
 * volume, ENODEV; a plan that breaks its rules is EIO. The real mapping is
 * included by path, against the real plan error and errno values.
 */

#[path = "../../../../src/syscall/microkernel/data/plan_errno.rs"]
mod plan_errno;

/*
 * Which volume refusals are no disk: a disk pulled out under a write is
 * ENODEV, as the open of a volume with no disk is, and every other refusal
 * keeps its code (gone_errno.rs, and its arms in errno.rs).
 */
#[path = "../../../../src/syscall/microkernel/data/gone_errno.rs"]
mod gone_errno;

mod in_use;

#[cfg(test)]
mod tests {
    use super::plan_errno::plan_errno;
    use crate::fs::blockfs_volume::PlanError;
    use crate::syscall::microkernel::errnos::{ERRNO_IO, ERRNO_NODEV};

    #[test]
    fn a_disk_with_no_plan_is_no_data_volume() {
        assert_eq!(plan_errno(PlanError::NoPlan), ERRNO_NODEV);
        assert_eq!(ERRNO_NODEV, -19);
    }

    #[test]
    fn a_plan_that_breaks_its_rules_is_a_failing_disk() {
        for e in [
            PlanError::BelowFloor,
            PlanError::VolumeTooSmall,
            PlanError::PastEnd,
            PlanError::Overlap,
            PlanError::BadImport,
        ] {
            assert_eq!(plan_errno(e), ERRNO_IO, "{e:?}");
        }
    }

    use super::gone_errno::{no_disk, Cause};

    const ERRNO_TABLE: &str = include_str!("../../../../src/syscall/microkernel/data/errno.rs");

    #[test]
    fn a_disk_that_answered_as_no_disk_is_no_disk() {
        assert!(no_disk(Cause::Dead, false));
        assert!(no_disk(Cause::Dead, true));
    }

    #[test]
    fn a_crypto_layer_that_reached_no_disk_is_no_disk_only_once_the_disk_is_said_gone() {
        assert!(no_disk(Cause::Unavailable, true));
        assert!(!no_disk(Cause::Unavailable, false), "a disk not ready yet stays EIO");
        assert!(!no_disk(Cause::Other, true));
    }

    #[test]
    fn the_table_answers_enodev_for_a_disk_gone_under_a_write() {
        let flat: String = ERRNO_TABLE.split_whitespace().collect::<Vec<_>>().join(" ");
        for arm in [
            "VolumeError::BlockFs(BlockFsError::BlockDevice(BlockDeviceError::Dead)) => ERRNO_NODEV,",
            "VolumeError::BlockFs(BlockFsError::CryptoBlock(CryptoBlockError::DeviceUnavailable)) if no_disk(Cause::Unavailable, crate::hardware::block_device::kept_disk_gone()) => { ERRNO_NODEV }",
        ] {
            assert!(flat.contains(arm), "{arm}");
        }
    }

    #[test]
    fn every_other_code_of_the_table_is_as_it_was() {
        let flat: String = ERRNO_TABLE.split_whitespace().collect::<Vec<_>>().join(" ");
        for arm in [
            "| VolumeError::NotPassphraseKeyed => ERRNO_NOENT,",
            "| VolumeError::VolumeExists => ERRNO_EXIST,",
            "VolumeError::BlockFs(BlockFsError::OutOfSpace) => ERRNO_NOSPC,",
            "| VolumeError::NoMemory => ERRNO_NOMEM,",
            "| VolumeError::WrongPassphrase => ERRNO_ACCES,",
            "| VolumeError::Importing => ERRNO_BUSY,",
            "VolumeError::Device(BlockDeviceError::NotReady) => ERRNO_AGAIN,",
            "VolumeError::Device(BlockDeviceError::Dead) => ERRNO_NODEV,",
            "VolumeError::DigestMismatch => ERRNO_BADMSG,",
            "VolumeError::Plan(p) => plan_errno(p),",
            "ERRNO_IO",
        ] {
            assert!(flat.contains(arm), "{arm}");
        }
        // The arms that answer ENODEV: the open with no disk, and the two above.
        assert_eq!(flat.matches("ERRNO_NODEV").count(), 4, "the import and three arms");
    }
}
