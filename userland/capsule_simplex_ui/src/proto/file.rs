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
//! preview is kept only when it is a PNG or JPEG data URI of at most
//! PREVIEW_MAX bytes, before anything decodes it.

use alloc::string::String;

use super::json::Value;

/// The longest inline preview kept, in bytes of its data URI.
pub const PREVIEW_MAX: usize = 64 * 1024;
const PREVIEW_KINDS: [&str; 2] = ["data:image/png;base64,", "data:image/jpg;base64,"];

/// Where a file stands, as the core says it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileState {
    /// Offered by the other side, not yet taken.
    Offered,
    /// Being received.
    Receiving,
    /// Received whole, in the files folder.
    Received,
    /// Sent, or being sent.
    Sending,
    /// It failed, was cancelled, or the core does not say.
    Stopped,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileInfo {
    pub id: i64,
    pub name: String,
    pub size: i64,
    pub state: FileState,
}

fn state(tag: Option<&str>) -> FileState {
    match tag.unwrap_or("") {
        "rcvInvitation" => FileState::Offered,
        "rcvAccepted" | "rcvTransfer" => FileState::Receiving,
        "rcvComplete" => FileState::Received,
        "sndStored" | "sndTransfer" | "sndComplete" => FileState::Sending,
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
        state: state(f.at(&["fileStatus", "type"]).str()),
    })
}

/// A picture's inline preview, kept only when small and of a known kind.
pub fn preview(item: &Value) -> Option<String> {
    let mc = item.at(&["content", "msgContent"]);
    if mc.get("type").str() != Some("image") {
        return None;
    }
    let uri = mc.get("image").str()?;
    let kind_ok = PREVIEW_KINDS.iter().any(|k| uri.starts_with(k));
    let body_ok =
        |b: &str| b.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'+' | b'/' | b'='));
    let fine =
        uri.len() <= PREVIEW_MAX && kind_ok && uri.split_once(',').is_some_and(|(_, b)| body_ok(b));
    fine.then(|| String::from(uri))
}
