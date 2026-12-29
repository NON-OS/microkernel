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

//! What the window knows: the chats, the open one, the compose line, where
//! the keys go, and the commands waiting for the core. Pure, so
//! simplex_ui_proofs holds it on the host.

pub mod apply;
pub mod asking;
pub mod begin;
pub mod box_ask;
pub mod box_file;
pub mod chat;
pub mod command;
pub mod compose;
pub mod connect;
pub mod copy;
pub mod delete;
pub mod dev_line;
pub mod files;
pub mod focus;
pub mod groups;
pub mod history;
pub mod home;
pub mod items;
pub mod keep;
pub mod key;
pub mod lost;

pub use focus::Key;
pub mod nav;
pub mod notify;
pub mod panel;
pub mod pick_ask;
pub mod read;
pub mod route;
pub mod says;
pub mod screen;
pub mod servers;
pub mod start;
pub mod start_again;
pub mod start_lost;
pub mod start_name;
pub mod start_phase;
pub mod start_probe;
pub mod state;
pub mod take;
pub mod transfer;
