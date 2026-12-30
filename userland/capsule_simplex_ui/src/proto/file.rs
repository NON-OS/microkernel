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

//! A chat item's file (the core's CIFile) and a picture's inline preview.
//! The name, size and state come from the other side, so the name is held
//! as every name is and refused by the box's rule when it would not fit; a
//! picture's preview is decoded within the limits of picture.rs.

use alloc::string::String;

use super::json::Value;

/// Where a file stands, as the core says it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileState {
    /// Offered by the other side, not yet taken.
    Offered,
    /// Being received.
    Receiving,
    /// Received whole, in the files folder.
    Received,
    /// Being sent: stored for the file server or on its way there.
    Sending,
    /// Sent whole to the file server, for the other side to take.
    Sent,
    /// The core keeps trying, and says why it waits.
    Waiting(Why),
    /// Receiving it ended without the file.
    NotReceived(Why),
    /// Sending it ended without the file reaching the file server.
    NotSent(Why),
    /// It was cancelled, or the core does not say.
    Stopped,
}

/// Why a file waits or ended without it, as the core's FileError says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// The file server no longer has it: it expired or the sender took it
    /// back (`auth`).
    Expired,
    /// The file is not there (`noFile`).
    Missing,
    /// The file server blocked it (`blocked`).
    Blocked,
    /// The file server cannot be reached.
    Unreachable,
    /// The file server speaks another version.
    OldServer,
    /// Anything else the core says.
    Other,
}

/// How far into the core's own words a reason is looked for.
const WORDS_MAX: usize = 256;

/// A reason in the core's own words, read only for what it names.
fn named(text: Option<&str>) -> Why {
    let t = text.unwrap_or("").as_bytes();
    let t = &t[..t.len().min(WORDS_MAX)];
    let has = |w: &[u8]| t.windows(w.len()).any(|x| x == w);
    if has(b"NETWORK") || has(b"TIMEOUT") {
        Why::Unreachable
    } else if has(b"NO_FILE") {
        Why::Expired
    } else {
        Why::Other
    }
}

fn why(e: &Value) -> Why {
    match e.get("type").str().unwrap_or("") {
        "auth" => Why::Expired,
        "noFile" => Why::Missing,
        "blocked" => Why::Blocked,
        "relay" => match e.at(&["srvError", "type"]).str().unwrap_or("") {
            "host" => Why::Unreachable,
            "version" => Why::OldServer,
            _ => named(e.at(&["srvError", "srvError"]).str()),
        },
        _ => named(e.get("fileError").str()),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileInfo {
    pub id: i64,
    pub name: String,
    pub size: i64,
    pub state: FileState,
}

fn state(s: &Value) -> FileState {
    match s.get("type").str().unwrap_or("") {
        "rcvInvitation" => FileState::Offered,
        "rcvAccepted" | "rcvTransfer" => FileState::Receiving,
        "rcvComplete" => FileState::Received,
        "sndStored" | "sndTransfer" => FileState::Sending,
        "sndComplete" => FileState::Sent,
        "rcvWarning" => FileState::Waiting(why(s.get("rcvFileError"))),
        "sndWarning" => FileState::Waiting(why(s.get("sndFileError"))),
        "rcvError" => FileState::NotReceived(why(s.get("rcvFileError"))),
        "sndError" => FileState::NotSent(why(s.get("sndFileError"))),
        _ => FileState::Stopped,
    }
}

/// The file of a chat item, when it has one with an id.
pub fn file(item: &Value) -> Option<FileInfo> {
    let f = item.get("file");
    Some(FileInfo {
        id: f.get("fileId").int()?,
        name: super::clean::name(f.get("fileName").str().unwrap_or("")),
        size: f.get("fileSize").int().unwrap_or(0).max(0),
        state: state(f.get("fileStatus")),
    })
}

/// A picture's inline preview, decoded within its limits (picture.rs).
pub fn preview(item: &Value) -> Option<super::picture::Picture> {
    let mc = item.at(&["content", "msgContent"]);
    if mc.get("type").str() != Some("image") {
        return None;
    }
    let uri = mc.get("image").str().unwrap_or("");
    Some(super::picture::picture(uri))
}
