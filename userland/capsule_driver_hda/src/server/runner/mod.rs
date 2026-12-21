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

//! The serving loop and the work it does between requests: the refill,
//! the interrupt poll, the jack, the codec reset, and the test builds'
//! feeds.

mod codec_reset;
mod jack_poll;
mod jack_schedule;
mod max_tx_body;
mod poll_irq;
mod refill;
mod refill_log;
mod run;
#[cfg(feature = "nonos-driver-hda-smoketest")]
mod selftest;
mod serve;
#[cfg(feature = "nonos-driver-hda-soak")]
mod soak;
mod status;
mod stream;

pub use run::run;
pub use status::run_status;
