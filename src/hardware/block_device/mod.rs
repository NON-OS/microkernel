// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

mod announce;
mod backend;
mod boot_class;
mod boot_groups;
mod boot_keep;
mod boot_loop;
mod boot_off;
mod boot_pass;
mod boot_row;
mod boot_row_rule;
mod boot_rule;
mod boot_walk_rule;
mod boot_when;
mod booted;
mod capacity;
mod census;
pub mod data_drive;
mod disk;
mod disk_record;
mod disk_state;
mod end_slot;
mod end_word;
mod error;
mod fit;
mod flush;
mod found;
mod gave_up;
mod geometry;
mod gone_rule;
mod gone_said;
mod gpt;
mod head_verdict;
mod identify;
pub mod import_read_rule;
mod kept;
mod kind;
pub(crate) mod leave;
mod left_empty;
mod lent;
mod map_ahci;
mod map_nvme;
mod map_usb_msc;
mod map_virtio;
mod mirror;
mod order;
mod other_disk;
mod placed;
#[cfg(feature = "nonos-matrix-usb-probe")]
pub mod probe;
#[cfg(feature = "nonos-matrix-usb-probe")]
mod probe_rule;
mod program_rule;
mod read;
mod refusal;
mod rows;
mod said;
mod said_rule;
mod seen;
mod seen_line;
mod select;
mod settle;
mod settle_said;
pub mod store_copy;
pub(crate) mod tools_write;
mod types;
mod verdict;
mod volume_rule;
mod volume_scope;
mod wait;
mod wait_since;
pub mod wire;
mod write;
pub(crate) mod write_window;

pub use backend::Backend;
pub use boot_pass::{boot_disk, in_use_disk};
pub use capacity::capacity;
pub use census::{census_close, census_departed, census_wait_over};
pub use disk::LentRead;
pub use disk_record::{record as disk_record, DiskOff, DiskState, KEEPING_DISK};
pub use disk_state::disk_state;
pub use end_slot::{driver_ended, spawn_refused};
pub use error::BlockDeviceError;
pub use flush::flush;
pub use geometry::geometry;
pub use gone_said::gone as kept_disk_gone;
pub use gpt::{Extent, Places};
pub use kept::{chosen, failed_for_boot, places, tools};
pub use kind::Kind;
pub use left_empty::left_empty;
pub use lent::lent_reader;
pub use placed::{plan_lba, read_plan_sector, read_store, write_plan_sector, write_store};
pub use read::{read, read_kept};
pub use select::selected;
pub use types::BlockGeometry;
pub use volume_scope::{disk_caller_admitted, volume_scope, VolumeScope};
pub use write::write;
