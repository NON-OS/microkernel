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

use crate::settings::schema::rows::{Block, Live, Pill, Row};

pub const SOUND: &[Block] = &[
    Block {
        title: "Output",
        note: Some(
            "Plays through wired and USB audio. Bluetooth audio isn't in this version of NØNOS.",
        ),
        pill: Pill::None,
        rows: &[
            Row::Live("Output device", Live::AudioOutput),
            Row::Field(Field::SoundEnabled),
            Row::Field(Field::Volume),
        ],
    },
    Block {
        title: "Alerts",
        note: None,
        pill: Pill::None,
        rows: &[Row::Field(Field::AlertSounds)],
    },
];
