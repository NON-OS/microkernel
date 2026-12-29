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

mod artifact_path;
mod chmod;
mod close;
mod copy;
mod dirstat;
mod full_said;
mod generation;
mod healthcheck;
mod installer_gate;
mod journal;
mod links;
mod list;
mod lock;
mod mkdir;
mod open;
pub(super) mod path;
mod persist_gate;
mod persist_rule;
mod persist_said;
mod persist_said_rule;
mod positioned;
mod read;
mod rename;
mod rmdir;
mod search;
mod seek;
mod settimes;
mod stat;
mod store_forget;
mod store_install;
mod store_kept;
mod store_persist;
mod store_remove;
mod store_status;
mod store_uninstall;
mod truncate;
mod unlink;
mod usage;
mod util;
mod write;

use super::fs_gate::guard;

pub(super) use chmod::chmod;
pub(super) use close::{close, close_last};
pub(super) use copy::copy;
pub(super) use dirstat::dirstat;
pub(super) use generation::generation as generation_op;
pub(super) use healthcheck::healthcheck;
pub(super) use journal::{journal_list, journal_touch};
pub(super) use links::{readlink, symlink};
pub(super) use list::list;
pub(super) use lock::lock;
pub(super) use mkdir::mkdir;
pub(super) use open::open;
pub(super) use positioned::{pread, pwrite};
pub(super) use read::read;
pub(super) use rename::rename;
pub(super) use rmdir::rmdir;
pub(super) use search::search;
pub(super) use seek::seek;
pub(super) use settimes::settimes;
pub(super) use stat::stat;
pub(super) use store_forget::store_forget;
pub(super) use store_install::store_install;
pub(super) use store_kept::store_kept;
pub(super) use store_persist::store_persist;
pub(super) use store_remove::store_remove;
pub(super) use store_status::store_status;
pub(super) use store_uninstall::store_uninstall;
pub(super) use truncate::truncate;
pub(super) use unlink::unlink;
pub(super) use usage::usage;
pub(super) use util::split_caller;
pub(super) use write::write;
