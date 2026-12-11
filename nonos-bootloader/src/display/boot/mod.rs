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

mod crypto;
mod error;
mod handoff;
mod init;
pub mod layout;
pub mod ledger;
mod progress;
mod proofs;
pub mod quiet;
mod refusal;
mod stage;
mod status_line;
mod step_words;
mod steps;

pub use crypto::BootCryptoState;
pub use error::show_error_screen;
pub use handoff::show_handoff_message;
pub use init::{draw_log_card, init_boot_screen, reset_animation, tick_animation};
pub use progress::draw_boot_progress;
pub use proofs::{show_proofs, Proofs};
pub use quiet::{is_quiet, set_quiet};

pub use quiet::panels_off;
pub use stage::{get_boot_progress_percent, update_stage, StageStatus};
pub use status_line::draw_status_line;
