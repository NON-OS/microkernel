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

use crate::settings::schema::rows::{Block, Live, Pill, Row};

/// The Power card on the General page: a page of its own would put a
/// twelfth entry in the sidebar, which no longer fits the window at the
/// largest text size.
pub const POWER: Block = Block {
    title: "Power",
    note: Some("What this computer offers, and what N\u{d8}NOS does with it."),
    pill: Pill::None,
    rows: &[
        Row::Live("Battery", Live::Battery),
        Row::Live("Power profile", Live::PowerProfile),
        Row::Live("Sleep", Live::Sleep),
        Row::Live("Airplane mode", Live::Airplane),
        Row::Live("Closing the lid", Live::Lid),
    ],
};
