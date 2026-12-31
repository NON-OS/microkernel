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

//! One chat item, from a `chatItem` object: who wrote it, its text, when, and
//! how far it got.

use alloc::string::String;

use super::json::Value;
use super::status::Status;

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub id: i64,
    /// Written here, not received.
    pub sent: bool,
    /// Words or a file a person sent, not a line of the chat's own, such as
    /// what each side allows, which the core lists as an item too.
    pub said: bool,
    /// The member who wrote it, in a group; empty in a direct chat.
    pub author: String,
    pub text: String,
    /// The item's time as the core writes it, ISO 8601 in UTC.
    pub ts: String,
    pub status: Status,
    /// Deleted for everyone, and kept as a mark where it was.
    pub deleted: bool,
    /// It disappears by itself after its time.
    pub timed: bool,
    /// The file it carries, when it does (file.rs).
    pub file: Option<super::file::FileInfo>,
    /// A picture's inline preview, decoded, or why it is not shown.
    pub preview: Option<super::picture::Picture>,
}

/// What a message deleted for everyone shows in its place; what it said is
/// not kept.
pub const DELETED: &str = "message deleted";

/// The item that heads a chat in the core's own apps: it says nothing.
const BANNER: &str = "chatBanner";

fn text_of(item: &Value) -> String {
    if item.at(&["content", "type"]).str() == Some("rcvCall") {
        return String::from(crate::model::says::NO_CALLS);
    }
    let content = item.at(&["content", "msgContent", "text"]).str();
    let meta = item.at(&["meta", "itemText"]).str();
    super::clean::text(content.or(meta).unwrap_or(""))
}

pub fn item(item: &Value) -> Option<Item> {
    if item.at(&["content", "type"]).str() == Some(BANNER) {
        return None;
    }
    let meta = item.get("meta");
    let dir = item.get("chatDir");
    let sent = matches!(dir.get("type").str()?, "directSnd" | "groupSnd" | "localSnd");
    let author = dir.at(&["groupMember", "localDisplayName"]).str().unwrap_or("");
    let deleted = *meta.get("itemDeleted") != Value::Null;
    Some(Item {
        id: meta.get("itemId").int()?,
        sent,
        said: *item.at(&["content", "msgContent"]) != Value::Null,
        author: super::clean::name(author),
        text: if deleted { String::from(DELETED) } else { text_of(item) },
        ts: super::clean::words(meta.get("itemTs").str().unwrap_or("")),
        status: Status::from_json(meta.get("itemStatus")),
        deleted,
        timed: *meta.get("itemTimed") != Value::Null,
        file: if deleted { None } else { super::file::file(item) },
        preview: if deleted { None } else { super::file::preview(item) },
    })
}

/// The `HH:MM` of an item's time, or empty when it is not one.
pub fn clock(ts: &str) -> &str {
    ts.get(11..16).filter(|hm| hm.as_bytes().get(2) == Some(&b':')).unwrap_or("")
}
