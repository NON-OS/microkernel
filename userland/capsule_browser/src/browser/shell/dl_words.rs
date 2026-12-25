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

//! The plain words of a download that was not saved: why, short enough for
//! the value of its row, and what to do next, for the line under its name.
//! Every cause a save or a fetch gives is held here, in its own words.

use alloc::format;
use alloc::string::String;

use super::downloads::{human_bytes, MAX_SAVE};

/// The cause of a body too large to keep.
pub const TOO_LARGE: &str = "too large";
/// The cause of a body that came while four others still waited.
pub const BACKLOG: &str = "too many downloads waiting";
/// The cause of a save the file server was not there to take.
pub const OFFLINE: &str = "file server unavailable";
/// The cause of a file a script sent the tab to, which nobody asked for.
pub const UNASKED: &str = "not asked for";
/// The refusal of a keep the disk has no room for.
pub const DISK_FULL: &str = "no space left";

/// Why a download was not saved, from the cause a save or a fetch gave.
pub fn cause(code: &str) -> String {
    String::from(match code {
        /* Already in words, with the bytes that came. */
        c if c.starts_with("Cut off") => return String::from(c),
        TOO_LARGE => return format!("Larger than {} MB", MAX_SAVE >> 20),
        BACKLOG => "Too many at once",
        UNASKED => "The page started it, not you",
        OFFLINE => "The file store is not running",
        DISK_FULL => "The disk is full",
        "access denied" => "The Downloads folder refused it",
        "read-only" => "The disk can only be read",
        "drive removed" => "The disk was taken out",
        "vfs short write" => "The disk took only part of it",
        "already exists" => "Every free name was taken",
        "input/output error" => "The disk could not be written",
        "busy" | "try again" => "The file store was busy",
        "vfs path invalid" | "invalid request" => "Its name cannot be a file name",
        _ => "It could not be written",
    })
}

/// What to do about a download that `cause` says was not saved.
pub fn next(cause: &str) -> String {
    String::from(match cause {
        c if c.starts_with("Larger than") => {
            return format!("Only files up to {} MB can be downloaded", MAX_SAVE >> 20)
        }
        "Too many at once" => "Try again once the others are saved",
        "The page started it, not you" => "Follow its link yourself to download it",
        "The file store is not running" | "The file store was busy" => {
            "Download it again in a moment"
        }
        "The disk could not be written" => "Download it again; if it fails again, check the disk",
        "The disk is full" => "Free some space, then download it again",
        "The disk can only be read" => "Download it again once the disk can be written to",
        "The disk was taken out" => "Put the disk back, then download it again",
        "The disk took only part of it" => "Download it again; if it fails again, check the disk",
        "The Downloads folder refused it" => "Check that /home/Downloads can be written to",
        c if c.starts_with("Cut off") => "Download it again",
        _ => "Download it again",
    })
}

/// The refusal that takes a saved file away again, from the answer to its
/// keep: only a disk with no room for it. An amnesic boot or no disk keeps
/// it in memory for this boot, as the person chose at setup.
pub fn unkept(kept: Result<(), &'static str>) -> Option<&'static str> {
    match kept {
        Err(DISK_FULL) => Some(DISK_FULL),
        _ => None,
    }
}

/// The cause of a download whose connection closed after `got` bytes of
/// the `of` its server declared, when it declared them.
pub fn cut_off(got: u64, of: Option<u64>) -> String {
    match of {
        Some(of) => format!("Cut off at {} of {}", human_bytes(got), human_bytes(of)),
        None => format!("Cut off at {}", human_bytes(got)),
    }
}
