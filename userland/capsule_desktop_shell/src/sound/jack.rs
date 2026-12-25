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

//! The headphone jack as the audio service reports it now.

use super::audio_port::{forget, port};
use super::output::status;

/// The service's output code and flags, or None when it is not registered
/// or did not answer; a call that failed looks the service up again next.
pub fn jack_reading() -> Option<(u32, u32)> {
    let port = port()?;
    let reading = status(port);
    if reading.is_none() {
        forget();
    }
    reading
}
