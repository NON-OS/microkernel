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

//! The Wi-Fi state module of the panel, as far as the passphrase's buffer
//! needs: the wipe it is cleared by, the buffer, and its proofs.

use crate::wipe::wipe;

#[path = "../../capsule_settings/src/settings/state/wifi/secret.rs"]
pub(crate) mod secret;

#[path = "secret_tests.rs"]
mod secret_tests;
