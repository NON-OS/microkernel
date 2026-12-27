// NONOS Operating System (AGPL-3.0-or-later)
//! The trackpad firmware of the macOS this runs in, made into the two blocks
//! the first stage finds behind its kernel (docs/apple/firmware.md). Only
//! bytes are handled here: flow_firmware.rs reads the files, and nothing in
//! this folder names a path of the Mac or writes one.
//!
//! Every reason to go without the firmware is one plain phrase, for the
//! person who asked for it.

pub mod blocks;
pub mod build_manifest;
pub mod im4p;
pub mod plist;
mod plist_tags;
pub mod trackpad;

pub type Why = &'static str;
