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

mod attest_flow;
mod binding_flow;
mod estimate_refusal;
mod files;
mod kec;
pub(crate) mod pool_page;
pub(crate) mod pool_poll;
mod pool_words;
pub mod send_answer;
mod send_ask;
pub mod send_drive;
mod send_retry;
pub mod send_sign;
pub mod send_start;
pub mod sending;
mod sign;
mod ui;
pub mod views;
mod views_poll;
mod work_flow;

pub use attest_flow::sign_attest;
pub use binding_flow::{load, sign_binding, why};
pub use kec::{Kec, Noted};
pub use ui::{PublisherUi, FOCUS_AGENT, FOCUS_AMOUNT, FOCUS_MACHINE, FOCUS_PATH, FOCUS_URI};
pub use work_flow::{list_call, NOT_ITS_LISTING, UNPRICED};
