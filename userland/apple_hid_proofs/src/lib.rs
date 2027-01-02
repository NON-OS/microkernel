// NONOS Operating System (AGPL-3.0-or-later)
//! Host proofs of driver.apple_hid0: the capsule files, mounted, reading the
//! relay of the kernel through its own call, against a model of the keyboard
//! and the trackpad behind it.

extern crate alloc;

#[path = "../../capsule_driver_apple_hid/src/click.rs"]
pub mod click;
#[path = "../../capsule_driver_apple_hid/src/count.rs"]
pub mod count;
pub mod hid;
#[path = "../../../src/arch/aarch64/apple/hid_record.rs"]
pub mod hid_record;
#[path = "../../capsule_driver_apple_hid/src/input.rs"]
pub mod input;
#[path = "../../capsule_driver_apple_hid/src/interface.rs"]
pub mod interface;
#[path = "../../capsule_driver_apple_hid/src/interfaces.rs"]
pub mod interfaces;
#[path = "../../capsule_driver_apple_hid/src/keyboard.rs"]
pub mod keyboard;
#[path = "../../capsule_driver_apple_hid/src/layer.rs"]
pub mod layer;
#[path = "../../capsule_driver_apple_hid/src/mouse.rs"]
pub mod mouse;
#[path = "../../capsule_driver_apple_hid/src/pad.rs"]
pub mod pad;
#[path = "../../capsule_driver_apple_hid/src/press.rs"]
pub mod press;
#[path = "../../capsule_driver_apple_hid/src/read.rs"]
pub mod read;
#[path = "../../capsule_driver_apple_hid/src/say.rs"]
pub mod say;
#[path = "../../capsule_driver_apple_hid/src/trackpad.rs"]
pub mod trackpad;
#[path = "../../capsule_driver_apple_hid/src/turn.rs"]
pub mod turn;
#[path = "../../capsule_driver_apple_hid/src/typing.rs"]
pub mod typing;

pub mod model;

mod state {
    pub use crate::count::Posts as State;
}

mod diag {
    pub use crate::say::line;
}

mod descriptors {
    pub use nonos_hid_decode::report;
}

#[cfg(test)]
mod gap_tests;
#[cfg(test)]
mod interface_tests;
#[cfg(test)]
mod keys_tests;
#[cfg(test)]
mod layer_tests;
#[cfg(test)]
mod m5_tests;
#[cfg(test)]
mod pad_hand;
#[cfg(test)]
mod pad_tests;
// The reports of the pad as the proofs of its decoder lay them out.
#[cfg(test)]
#[path = "../../input_proofs/src/apple_pad_wire.rs"]
mod pad_wire;
#[cfg(test)]
mod press_tests;
#[cfg(test)]
mod quiet_tests;
#[cfg(test)]
mod refused_tests;
#[cfg(test)]
mod relay_tests;
#[cfg(test)]
mod restart_tests;
#[cfg(test)]
mod speed_tests;
#[cfg(test)]
mod typing_tests;
