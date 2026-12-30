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

//! The Settings window on the host: its modules as the capsule declares them,
//! and its text held to the strip it is drawn in.

mod airplane;
mod bt;
mod bt_outcome;
mod census;
mod clock;
#[path = "../../../boot_screen_proofs/tests/screens/deflate.rs"]
mod deflate;
mod fit;
#[path = "../../../setup_screen_proofs/tests/screens/golden.rs"]
mod golden;
mod keys;
mod network_access;
mod no_card;
mod no_internet;
mod no_radio;
#[path = "../../../setup_screen_proofs/tests/screens/png.rs"]
mod png;
mod power;
mod route_reach;
mod scan_list;
mod scan_words;
mod security;
mod sent_list;
#[path = "../../../setup_screen_proofs/tests/screens/shot.rs"]
mod shot;
mod titles;
mod whole;
mod wifi_join;
mod wifi_join_plain;
mod wifi_rejoin;
mod wifi_steps;
