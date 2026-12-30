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

mod call;
mod chmod;
mod copy;
mod deadline;
mod dirstat;
mod errmsg;
mod journal_list;
mod journal_touch;
mod kept_body;
mod list_children;
pub mod list_pages;
mod list_paths;
mod mkdir;
mod open_write;
mod persist;
mod read_file;
mod rename;
mod resolve;
mod rmdir;
mod search;
mod stat;
mod stat_full;
mod store_disk;
mod store_install;
mod store_kept;
mod store_remove;
mod store_status;
mod store_uninstall;
mod stream;
mod stream_read;
mod truncate;
mod types;
mod unlink;
mod usage;
mod write_file;
mod writer;

pub use chmod::chmod;
pub use copy::copy;
pub use deadline::{set_deadline_ms, TIMEOUT};
pub use dirstat::dirstat;
pub use errmsg::{errmsg, read_refused, BUSY, NO_SPACE, READ_ONLY};
pub use journal_list::journal_list;
pub use journal_touch::journal_touch;
pub use kept_body::{kept_body, KeptAs};
pub use list_children::list_children;
pub use list_paths::{list_paths, list_paths_why, ListFail};
pub use mkdir::{mkdir, mkdir_one};
pub use persist::persist;
pub use read_file::{read_file, read_file_why, read_file_within, ReadFailed};
pub use rename::rename;
pub use rmdir::rmdir;
pub use search::{search, search_page, Hit, SEARCH_CASE, SEARCH_CONTENT, SEARCH_NAMES};
pub use stat::{lookup, stat};
pub use stat_full::stat_full;
pub use store_disk::{store_has_disk, store_was_read, NO_DISK};
pub use store_install::store_install;
pub use store_kept::{forget, kept_in};
pub use store_remove::store_remove;
pub use store_status::{store_early_settled, store_settled, store_status};
pub use store_uninstall::store_uninstall;
pub use stream::VfsStream;
pub use truncate::truncate;
pub use unlink::unlink;
pub use usage::{usage, usage_space, Space, Usage};
pub use write_file::{write_file, write_new};
pub use writer::VfsWriter;
