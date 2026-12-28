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

mod boot_controller;
mod boot_device;
mod boot_partition;
mod device_kind;
mod disk_mirror;
pub mod floor_shadow;
mod gpt_entry;
mod gpt_names;
mod load;
mod own_disk;
mod own_volume;
mod pages;
mod read;
mod read_retry;
mod reading;
mod reading_line;
mod shadow_read;
mod store_copy;
mod types;
mod volume_rule;
mod volumes;

pub use boot_controller::boot_controller;
pub use boot_device::boot_device;
pub use boot_partition::boot_partition;
pub use device_kind::BootDevice;
pub use disk_mirror::disk_mirror;
pub use load::{file_exists, load_file_from_esp, load_kernel_binary};
pub use own_volume::own_volume;
pub use shadow_read::read_floor_shadow;
pub use store_copy::store_copy;
pub use types::{FileLoadError, FileResult};
pub use volumes::open_root;
