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
//! Airplane mode's own card, the last of the Wi-Fi page and of the Bluetooth
//! page, so neither page's own cards move for it.

use nonos_policy_proto::Field;

use crate::settings::schema::rows::{Block, Pill, Row};

pub const AIRPLANE: Block = Block {
    title: "Airplane mode",
    note: Some("One switch for both radios. The menu bar says when it is on."),
    pill: Pill::None,
    rows: &[Row::Field(Field::AirplaneMode)],
};
