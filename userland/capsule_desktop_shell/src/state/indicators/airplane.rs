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
//! Whether Airplane mode is on, as the policy store answers Settings'
//! switch (`AirplaneMode`), read with the clock's settings
//! (server/runner/refresh_clock.rs); the words are airplane_text.rs's.

use core::sync::atomic::{AtomicBool, Ordering};

static ON: AtomicBool = AtomicBool::new(false);

/// Follow the setting; an unanswered read keeps the last value.
pub fn follow(port: u32) {
    if port == 0 {
        return;
    }
    let field = nonos_policy_proto::Field::AirplaneMode;
    if let Some(v) = nonos_policy_client::get_bool(port, field) {
        ON.store(v, Ordering::Relaxed);
    }
}

pub fn on() -> bool {
    ON.load(Ordering::Relaxed)
}
