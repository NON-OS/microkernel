// NONOS Operating System (AGPL-3.0-or-later)
//! `crate::hid` as the capsule has it (its hid/mod.rs): the key code of the
//! USB keyboard driver. Only the layout policy, which asks the policy store
//! over IPC, is replaced: by the stand-in of the USB keyboard proofs.

#[path = "../../../usb_proofs/src/hid/active.rs"]
mod active;
#[path = "../../../capsule_driver_usb_hid/src/hid/key_event.rs"]
mod key_event;
#[path = "../../../capsule_driver_usb_hid/src/hid/key_post.rs"]
mod key_post;
#[path = "../../../capsule_driver_usb_hid/src/hid/keyboard/mod.rs"]
pub mod keyboard;
#[path = "../../../capsule_driver_usb_hid/src/hid/keymap/mod.rs"]
mod keymap;
#[path = "../../../capsule_driver_usb_hid/src/hid/post_failures.rs"]
pub mod post_failures;
#[path = "../../../capsule_driver_usb_hid/src/hid/post_key.rs"]
mod post_key;
#[path = "../../../capsule_driver_usb_hid/src/hid/post_wire.rs"]
mod post_wire;
#[path = "../../../capsule_driver_apple_hid/src/hid/report.rs"]
pub mod report;

pub use nonos_hid_decode::apple_pad::Sample as TouchSample;
pub use nonos_hid_decode::usage_keycode;
