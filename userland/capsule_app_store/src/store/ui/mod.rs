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

//! The painter.

mod built_here;
mod bytes;
mod card;
pub mod chrome;
mod counter;
pub mod detail;
mod detail_foot;
mod developer_key;
mod frame;
mod gate_fit;
mod gates;
pub mod geometry;
mod headline;
mod headline_failed;
mod hex;
pub mod hover;
mod hover_look;
pub mod metrics;
mod price_lines;
mod proof_pane;
mod rebuilt;
mod review_draft;
mod reviews;
mod rows;
mod standing;
mod status;
mod tab_strip;
pub mod target;
mod tier_path;

pub use frame::frame;
