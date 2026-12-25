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

use nonos_policy_proto::Field;

use crate::settings::schema::access_knob::Knob;
use crate::settings::schema::rows::{Block, Pill, Row};

pub const APPEARANCE: &[Block] = &[
    Block {
        title: "Theme",
        note: Some("Every app follows this, within about a second."),
        pill: Pill::None,
        rows: &[
            Row::Field(Field::Theme),
            Row::Field(Field::HighContrast),
            Row::Field(Field::AnimationsEnabled),
            Row::Field(Field::FontSize),
        ],
    },
    Block { title: "Desktop", note: None, pill: Pill::None, rows: &[Row::Field(Field::Wallpaper)] },
    Block {
        title: "Wallpapers kept",
        note: Some("Only these are read into a session. The desktop's is always kept."),
        pill: Pill::None,
        rows: &[Row::Field(Field::WallpapersKept), Row::Wallpapers],
    },
    Block {
        title: "Pointer",
        note: None,
        pill: Pill::None,
        rows: &[Row::Field(Field::MouseSensitivity)],
    },
    Block {
        title: "Displays",
        note: Some("Extended waits for a second display; each display has its own scale. Brightness follows the brightness keys and is not kept: it starts where the firmware leaves it each time NØNOS starts."),
        pill: Pill::None,
        rows: &[
            Row::Access(Knob::Graphics),
            Row::Access(Knob::Arrange),
            Row::Access(Knob::Screen),
            Row::Access(Knob::Scale),
            Row::Access(Knob::Brightness),
        ],
    },
];
