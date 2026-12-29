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

//! The Linux personality: everything this system knows about Linux, in
//! one capsule that holds the capabilities its guests do not.

mod abi;
mod app;
mod applets;
mod attest;
mod attest_drive;
mod attest_local;
mod attest_paths;
mod attest_publisher;
mod attest_seen;
mod attest_words;
mod boot_guest;
mod box_only;
mod boxed;
mod built_in;
mod call;
mod console;
mod env;
mod file;
mod gtk_prep;
mod guest;
mod heap;
mod heap_choice;
mod image;
mod install;
mod keep;
mod launch;
mod net;
mod origin;
mod program_max;
mod pty;
mod recent;
mod recent_say;
mod request;
mod request_install;
mod run_mode;
mod run_room;
mod run_room_say;
mod say;
mod seal_note;
mod selftest_panic;
pub mod serve;
mod settle;
mod source;
mod source_named;
mod source_run;
mod start;
mod start_guest;
mod start_home;
mod start_install;
mod start_say;
mod start_stop;
mod start_time;
mod start_words;
mod store_why;
mod terminal;
mod terminal_box;
mod terminal_hand;
mod terminal_launch;
mod terminal_path;
mod terminal_want;
mod unix;
mod wayland;
mod whole;
mod window_tile;

pub use start::run;
