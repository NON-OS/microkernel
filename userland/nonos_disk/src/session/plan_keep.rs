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

//! The plan for an update: the layout of the installed disk and identifiers
//! in place of a fresh layout and fresh ones, the boot partition volume
//! laid over the extent it already has, and the new store. Built with no
//! device access, as the plan of an install is, from what `read_installed` read.

use super::ids::{Ids, ENTROPY_BYTES};
use super::plan::Plan;
use crate::fat32::PlanError;
use crate::image::NonosImage;
use crate::keep::{read_installed, volume_for, Installed, Keep};
use crate::sink::BlockSink;
use crate::store::StoreImage;
use crate::writer::WriteError;

impl<'a> Plan<'a> {
    /// `entropy` seeds the FAT volume of the boot partition id alone: the disk
    /// and its partitions keep the GUIDs their table gives them, since the
    /// table is not written.
    pub fn keep(
        installed: &Installed,
        image: &NonosImage<'a>,
        store: StoreImage,
        entropy: [u8; ENTROPY_BYTES],
    ) -> Result<Plan<'a>, WriteError> {
        let layout = installed.layout;
        let too_small = WriteError::Volume(PlanError::TooSmall.into());
        // The boot partition keeps its extent: a package it would not hold
        // is left out, as on a fresh disk.
        let fitted = match volume_for(&layout.esp, image) {
            Some(v) => Some((*image, v)),
            None if !image.firmware.is_empty() => {
                let bare = image.without_firmware();
                volume_for(&layout.esp, &bare).map(|v| (bare, v))
            }
            None => None,
        };
        let (image, (geometry, placed)) = fitted.ok_or(too_small)?;
        let fresh = Ids::from_entropy(&entropy);
        let ids = Ids { disk: installed.disk, partitions: installed.partitions, ..fresh };
        Ok(Plan { layout, geometry, placed, image, store, ids, keep: true })
    }

    /// Confirm the prepared disk and its data readiness before any update write.
    pub(super) fn check_update_target(&self, sink: &mut dyn BlockSink) -> Result<(), WriteError> {
        let expected =
            Installed { layout: self.layout, disk: self.ids.disk, partitions: self.ids.partitions };
        match read_installed(sink) {
            Keep::Ready(current) if current == expected => Ok(()),
            _ => Err(WriteError::UpdateTargetChanged),
        }
    }
}
