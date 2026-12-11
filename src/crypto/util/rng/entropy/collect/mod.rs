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

//! Entropy collection for the RNG: word reads, init, the seed pool, the
//! boot source report and seed mixing.

mod get;
mod init;
mod pool;
mod report;
mod seed;

pub use get::{get_entropy64, get_entropy64_secure, get_tsc_entropy};
pub use init::{init_entropy, mark_bootloader_entropy_provided};
pub use pool::collect_seed_entropy_secure;
pub use report::report_entropy_sources;
pub use seed::{collect_seed_entropy, mix_entropy_into_seed};
