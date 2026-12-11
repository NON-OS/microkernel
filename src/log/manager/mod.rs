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

//! The log manager: the global `LOGGER` and panic flag, its init and RAM
//! log wipe, and the log and read API.

mod api;
mod lifecycle;
mod state;

pub use api::{
    clear_log_buffer, enter_panic_mode, get_log_entries, get_recent_logs, log, log_critical,
    log_entry_count, try_get_logger,
};
pub use lifecycle::{init, wipe_ram_log};
pub use state::{LogManager, LOGGER, PANIC_MODE};
