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

//! This version of NONOS carries no Bluetooth audio, so a person with
//! Bluetooth headphones is told so where they look: on the Bluetooth page,
//! where the scan never shows them, and under Sound's output, where they
//! never appear.

use crate::settings::schema::blocks_for;
use crate::settings::section::Section;

fn notes(section: Section) -> Vec<&'static str> {
    blocks_for(section).iter().filter_map(|b| b.note).collect()
}

#[test]
fn bluetooth_and_sound_say_bluetooth_audio_is_not_in_this_version() {
    const SAID: &str = "Bluetooth audio isn't in this version of NØNOS.";
    let bt = notes(Section::Bluetooth).join(" ");
    assert!(bt.contains(SAID), "{bt}");
    let sound = notes(Section::Sound).join(" ");
    assert!(sound.contains(SAID), "{sound}");
}
