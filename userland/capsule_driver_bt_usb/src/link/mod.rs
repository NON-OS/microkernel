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

//! One LE link to a HID device: found, opened, paired or resumed from
//! its bond, encrypted, served over ATT, and ended, with the user asked
//! where pairing needs them.

mod acl;
mod again;
pub mod aimed;
mod alive;
mod answered;
mod att;
mod begin;
mod desk;
mod encrypt;
mod end;
mod env;
mod event;
pub mod find;
mod flush;
mod forget;
mod hangup;
mod heard;
mod listen;
mod open;
mod paired;
pub mod pick;
mod post;
mod private;
mod sealed;
mod serve;
pub mod session;
mod smp;
mod stray;
mod timers;
pub mod trust;
pub mod us;
mod user;

pub use answered::{FORGOTTEN, OFF};
pub use begin::begin;
pub use desk::{Answer, Asked, Desk};
pub use end::End;
pub use env::Env;
pub use find::{find_hid_with, look_scan};
pub use forget::forget;
pub use hangup::hang_up;
pub use private::Private;
pub use serve::serve;
