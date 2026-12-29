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

//! Host proofs for the input decoders. Each `#[path]` include pulls in the real
//! driver source so the tests pin production decode logic, not a copy. The
//! module names match what the included files reach for via `super::`.

// PS/2 mouse packet decoder and the event type it returns.
#[path = "../../capsule_driver_ps2_input/src/mouse/axis.rs"]
pub mod axis;
#[path = "../../capsule_driver_ps2_input/src/mouse/event.rs"]
pub mod event;
#[path = "../../capsule_driver_ps2_input/src/mouse/packet.rs"]
pub mod packet;
// The PS/2 keycode table apps read for the keys that are not characters, and
// the map of the USB HID driver onto it.
#[path = "../../capsule_driver_ps2_input/src/keymap/set1/keycodes.rs"]
pub mod ps2_keycodes;
pub use nonos_hid_decode::usage_keycode as usb_usage_keycode;
// The USB the key repeat of HID driver, which a PS/2 keyboard does itself.
pub use nonos_hid_decode::repeat as usb_key_repeat;
// What the PS/2 driver posts to the input ring for one decoded packet.
#[path = "../../capsule_driver_ps2_input/src/mouse/post.rs"]
pub mod ps2_mouse_post;

// The i2c-hid mouse sample type the HID mouse decode returns.
#[path = "../../capsule_driver_i2c_hid/src/input/sample.rs"]
pub mod sample;
// The sample types at `crate::input::sample`, where the HID mouse decode names
// them.
pub mod input {
    pub use crate::sample;
}

// The HID report-descriptor parser and the absolute-touch decoder, under
// the path the files of the driver name them by, `crate::hid`.
pub mod hid;

// The touchpad gesture state machine (tap, move, two-finger scroll).
#[path = "../../capsule_driver_i2c_hid/src/input/gesture/mod.rs"]
pub mod gesture;

// The damage accumulator of the compositor, whose coalescing must never drop a
// damaged pixel or the screen tears.
#[path = "../../compositor/src/state/damage/mod.rs"]
pub mod damage;

// The input router routing, whole (router.rs), and its route tree.
mod router;

// The window manager's notice frames, as it encodes them, for the router's
// focus notices.
#[path = "../../capsule_wm/src/protocol/notify.rs"]
pub mod wm_notify;
pub use router::*;
// The compositor pid the router sends the pointer to, kept and asked again.
#[path = "../../capsule_input_router/src/clients/compositor/pid_cache.rs"]
pub mod pid_cache;

#[path = "../../capsule_input_router/src/route/mod.rs"]
pub mod route;
// The time the router sets on an event the kernel ring hands it with none.
#[path = "../../capsule_input_router/src/sources/stamp.rs"]
pub mod router_stamp;

// nonos_libc reading of the delivery frame of the router, against the shim
// InputEvent: the decoder every client links.
#[cfg(test)]
#[path = "."]
mod libc_frame {
    pub mod types {
        pub use nonos_libc::InputEvent;
    }
    #[path = "../../libc/src/surface_registry/delivery.rs"]
    pub mod delivery;
}

#[cfg(test)]
mod delivery_frame_tests;
#[cfg(test)]
mod router_desk;
#[cfg(test)]
pub mod router_tests;
#[cfg(test)]
mod tests;
