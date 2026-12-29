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

//! Groups as the core speaks of them: a `groupInfo`, the person's own place
//! in it (`membership.memberStatus`), its members, and the events of making,
//! inviting, joining, leaving, being removed and a group that ended. Every
//! name in them is held as every name from outside is.

use alloc::string::String;
use alloc::vec::Vec;

use super::chat_ref::ChatRef;
use super::json::Value;

/// The person's own place in a group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    Member,
    /// Invited, not yet joined.
    Invited,
    Left,
    Removed,
    /// The group was deleted by its owner.
    Ended,
}

/// The place a `memberStatus` gives.
pub fn standing(status: Option<&str>) -> Standing {
    match status.unwrap_or("") {
        "invited" | "pending_approval" | "pending_review" => Standing::Invited,
        "left" => Standing::Left,
        "removed" => Standing::Removed,
        "deleted" => Standing::Ended,
        _ => Standing::Member,
    }
}

/// What the core said of a group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GroupEvent {
    /// `groupCreated`.
    Created(ChatRef, String),
    /// `receivedGroupInvitation`: `by` invites the person.
    Invited { chat: ChatRef, group: String, by: String },
    /// `sentGroupInvitation`: the person invited `contact`.
    SentInvite { group: String, contact: String },
    /// `userAcceptedGroupSent`: joining.
    Joining(ChatRef, String),
    /// `userJoinedGroup`, `joinedGroupMember`, `connectedToGroupMember`.
    Joined { chat: ChatRef, group: String, member: String },
    /// `leftMemberUser` (member None: the person) or `leftMember`.
    Left { chat: ChatRef, group: String, member: Option<String> },
    /// `deletedMemberUser` (member None: the person) or `deletedMember`.
    Removed { chat: ChatRef, group: String, member: Option<String> },
    /// `groupDeleted`.
    Ended(ChatRef, String),
    /// `groupMembers`: the names of the members besides the person.
    Members(ChatRef, Vec<String>),
}

/// A group's reference, name and the person's place in it, from a `groupInfo`.
pub fn group(g: &Value) -> Option<(ChatRef, String, Standing)> {
    let id = g.get("groupId").int()?;
    let shown = g.at(&["groupProfile", "displayName"]).str().filter(|s| !s.is_empty());
    let name = super::clean::name(shown.or(g.get("localDisplayName").str()).unwrap_or(""));
    Some((ChatRef::group(id), name, standing(g.at(&["membership", "memberStatus"]).str())))
}

/// A member's name: its profile's, else the local one.
pub fn member_name(m: &Value) -> String {
    let shown = m.at(&["memberProfile", "displayName"]).str().filter(|s| !s.is_empty());
    super::clean::name(shown.or(m.get("localDisplayName").str()).unwrap_or(""))
}

fn contact_name(c: &Value) -> String {
    let shown = c.at(&["profile", "displayName"]).str().filter(|s| !s.is_empty());
    super::clean::name(shown.or(c.get("localDisplayName").str()).unwrap_or(""))
}

/// The group event of a `resp` of type `kind`, when it is one.
pub fn event(kind: &str, v: &Value) -> Option<GroupEvent> {
    let (chat, name, _) =
        group(v.get("groupInfo")).or_else(|| group(v.at(&["group", "groupInfo"])))?;
    Some(match kind {
        "groupCreated" => GroupEvent::Created(chat, name),
        "receivedGroupInvitation" => {
            GroupEvent::Invited { chat, group: name, by: contact_name(v.get("contact")) }
        }
        "sentGroupInvitation" => {
            GroupEvent::SentInvite { group: name, contact: contact_name(v.get("contact")) }
        }
        "userAcceptedGroupSent" => GroupEvent::Joining(chat, name),
        "userJoinedGroup" => GroupEvent::Joined { chat, group: name, member: String::new() },
        "joinedGroupMember" | "connectedToGroupMember" => {
            GroupEvent::Joined { chat, group: name, member: member_name(v.get("member")) }
        }
        "leftMemberUser" => GroupEvent::Left { chat, group: name, member: None },
        "leftMember" => {
            GroupEvent::Left { chat, group: name, member: Some(member_name(v.get("member"))) }
        }
        "deletedMemberUser" => GroupEvent::Removed { chat, group: name, member: None },
        "deletedMember" => GroupEvent::Removed {
            chat,
            group: name,
            member: Some(member_name(v.get("deletedMember"))),
        },
        "groupDeleted" => GroupEvent::Ended(chat, name),
        "groupMembers" => {
            let members = v.at(&["group", "members"]).items();
            GroupEvent::Members(chat, members.iter().map(member_name).collect())
        }
        _ => return None,
    })
}
