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
mod axis;
// The rule HID over I2C says its dropped touchpad input by.
#[path = "../../../capsule_driver_i2c_hid/src/input/drop_run.rs"]
pub mod drop_run;
mod dropped;
mod event;
mod packet;
mod parser;
mod post;
mod ring;
pub use dropped::MouseDrops;
pub use parser::MouseParser;
pub use post::publish as publish_mouse;
pub use ring::MouseRing;
