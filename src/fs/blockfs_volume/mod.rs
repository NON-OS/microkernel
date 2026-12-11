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

//! The mounted BlockFS volume of the kernel: declares the key, passphrase, plan,
//! import, handover and file modules and re-exports the volume operations
//! that read, write, list, import and remove files.

mod create;
mod direct_pick;
mod direct_read;
mod error;
mod floor_shadow;
mod format_volume;
mod handover;
mod hex;
mod import;
mod import_feed;
mod import_guard;
mod import_one;
mod import_record;
mod import_stream;
mod imported;
mod key_header;
mod key_header_io;
mod key_pick;
mod key_seal;
mod key_wrap;
mod list;
mod live;
mod live_rule;
mod mount_or_format;
mod mount_volume;
mod open_machine;
mod opened;
mod passphrase;
mod passphrase_create;
mod passphrase_key;
mod passphrase_open;
mod plan;
mod plan_read;
mod plan_types;
mod read;
mod read_all;
mod read_at;
mod read_to;
mod reclaim;
mod remove;
mod remove_import;
mod ring_blank;
mod say;
mod session;
mod shadow_field;
mod stat;
pub(crate) mod state;
mod user_obj;
mod write;
mod write_or_create;

pub use create::create;
pub(crate) use direct_read::{direct_read, DirectError};
pub use error::VolumeError;
pub use format_volume::format_volume;
pub use handover::{prepare_handover, HandoverRefusal};
pub use import::import;
pub use import_feed::{stream_begin, stream_finish, stream_write, Begun, StreamError};
pub use imported::Imported;
pub use list::list;
pub use live::live;
pub use mount_volume::mount_volume;
pub use open_machine::open_machine_volume;
pub use passphrase::passphrase_volume;
pub use plan::parse_plan;
pub use plan_types::{Plan, PlanError, DATA_FLOOR, MAX_IMPORTS, PLAN_LBA};
pub use read_all::{read_all, WHOLE_READ_MAX};
pub use session::keeping_on;
pub use stat::stat;
pub use user_obj::{user_put, user_read, user_remove, user_size, OBJECT_MAX};
pub use {read::read, read_at::read_at, read_to::read_to};
pub use {remove::remove, remove_import::remove_import};
pub use {write::write, write_or_create::write_or_create};
