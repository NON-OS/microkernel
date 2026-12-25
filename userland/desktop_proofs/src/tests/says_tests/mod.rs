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

//! The desktop says what did not happen, in words that fit a toast, and the
//! menu bar claims no battery state it was never given: a reading is a
//! percent, no battery is "No battery", and an unreadable one says so.

mod airplane;
mod apps;
mod bar_words;
mod battery;
mod heat;
mod hostile;
mod launches;
mod no_internet;
mod safe_display;
mod time_left;
