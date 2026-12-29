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

//! Groups, from the shapes of the core's v7.0.3 API (GroupInfo, GroupMember,
//! the group events): making one, inviting a contact, an invitation taken,
//! several members joining and listed, who wrote what, leaving, being
//! removed and a group that ended; a group the person is not in takes no
//! message, and every name the core sends is held.

use crate::fixture::event;
use crate::history_tests::{opened, CONTACT};
use crate::model::focus::Focus;
use crate::model::groups::{BAD_GROUP_NAME, NOT_A_GROUP};
use crate::model::state::Model;
use crate::proto::chat_ref::ChatRef;
use crate::proto::cmd::Cmd;
use crate::proto::group::Standing;

const GROUP: i64 = 3;

fn member(id: i64, name: &str, status: &str) -> String {
    format!(
        r#"{{"groupMemberId":{id},"groupId":{GROUP},"memberId":"m{id}","memberRole":"member","memberStatus":"{status}","localDisplayName":"{name}","memberProfile":{{"displayName":"{name}","fullName":""}}}}"#
    )
}

fn group_info(status: &str) -> String {
    format!(
        r#"{{"groupId":{GROUP},"localDisplayName":"team","groupProfile":{{"displayName":"team","fullName":""}},"membership":{}}}"#,
        member(1, "me", status)
    )
}

fn say(m: &mut Model, json: &str) {
    assert!(m.apply(event(json)), "{json}");
}

fn line(m: &mut Model, text: &str) -> bool {
    m.outbox.clear();
    (m.focus, m.compose) = (Focus::Compose, String::from(text));
    m.submit()
}

fn here() -> ChatRef {
    ChatRef::group(GROUP)
}

fn standing(m: &Model) -> Standing {
    m.chats[m.find(here()).unwrap()].standing
}

/// A window with contact 7, bob, and the group made and open.
fn made() -> Model {
    let mut m = opened(1, 3);
    line(&mut m, "/group team");
    assert_eq!(m.outbox, [Cmd::NewGroup("team".into())]);
    assert_eq!(m.outbox[0].text(), r#"/_group 1 {"displayName":"team","fullName":""}"#);
    say(&mut m, &format!(r#"{{"type":"groupCreated","groupInfo":{}}}"#, group_info("creator")));
    assert_eq!(m.selected, Some(here()));
    m
}

#[test]
fn a_group_is_made_and_a_contact_invited_by_name() {
    let mut m = made();
    assert_eq!(standing(&m), Standing::Member);
    assert!(m.notice.starts_with("made the group “team”"));
    line(&mut m, "/add bob");
    assert_eq!(m.outbox, [Cmd::AddMember(GROUP, CONTACT)]);
    assert_eq!(m.outbox[0].text(), "/_add #3 7 member");
    let contact =
        r#"{"contactId":7,"localDisplayName":"bob","profile":{"displayName":"bob","fullName":""}}"#;
    say(
        &mut m,
        &format!(
            r#"{{"type":"sentGroupInvitation","groupInfo":{},"contact":{contact},"member":{}}}"#,
            group_info("creator"),
            member(5, "bob", "invited")
        ),
    );
    assert_eq!(m.notice, "invited “bob” to “team”");
    line(&mut m, "/add nobody");
    assert!(m.outbox.is_empty());
    assert_eq!(m.notice, "no contact is named nobody");
    line(&mut m, "/add team");
    assert!(m.outbox.is_empty(), "a group is not a contact");
    line(&mut m, "/join");
    assert!(m.outbox.is_empty(), "no invitation to take");
    assert_eq!(m.notice, "there is no invitation to take in this group");
    for bad in ["/group ", "/group a\u{202e}b", &format!("/group {}", "g".repeat(65))] {
        let mut m = opened(1, 3);
        line(&mut m, bad);
        assert!(m.outbox.is_empty(), "{bad:?}");
    }
    let mut d = opened(1, 3);
    line(&mut d, "/group a\u{202e}b");
    assert_eq!(d.notice, BAD_GROUP_NAME);
    line(&mut d, "/members");
    assert_eq!(d.notice, NOT_A_GROUP, "a contact's chat is not a group");
}

#[test]
fn an_invitation_is_taken_and_the_group_takes_messages_only_once_joined() {
    let mut m = opened(1, 3);
    let contact =
        r#"{"contactId":7,"localDisplayName":"bob","profile":{"displayName":"bob","fullName":""}}"#;
    say(
        &mut m,
        &format!(
            r#"{{"type":"receivedGroupInvitation","groupInfo":{},"contact":{contact},"fromMemberRole":"admin","memberRole":"member"}}"#,
            group_info("invited")
        ),
    );
    assert_eq!(standing(&m), Standing::Invited);
    assert_eq!(m.notice, "“bob” invites you to “team”; open it and type /join");
    let at = m.find(here()).unwrap();
    m.select(at);
    assert!(!line(&mut m, "hello"), "no message before joining");
    assert!(m.outbox.iter().all(|c| !matches!(c, Cmd::Send(..))));
    line(&mut m, "/join");
    assert_eq!(m.outbox, [Cmd::JoinGroup(GROUP)]);
    assert_eq!(m.outbox[0].text(), "/_join #3");
    say(
        &mut m,
        &format!(r#"{{"type":"userAcceptedGroupSent","groupInfo":{}}}"#, group_info("accepted")),
    );
    assert_eq!(standing(&m), Standing::Member);
    assert!(line(&mut m, "hello"));
    assert_eq!(m.outbox, [Cmd::Send(here(), "hello".into())]);
    assert_eq!(m.outbox[0].text().split(' ').nth(1), Some("#3"));
}

#[test]
fn members_join_are_listed_and_each_message_names_who_wrote_it() {
    let mut m = made();
    say(
        &mut m,
        &format!(
            r#"{{"type":"joinedGroupMember","groupInfo":{},"member":{}}}"#,
            group_info("creator"),
            member(5, "bob", "connected")
        ),
    );
    assert_eq!(m.notice, "“bob” joined “team”");
    say(
        &mut m,
        &format!(
            r#"{{"type":"connectedToGroupMember","groupInfo":{},"member":{}}}"#,
            group_info("creator"),
            member(6, "carol\\u202e\\u0007", "connected")
        ),
    );
    assert_eq!(m.notice, "“carol” joined “team”", "a name is held");
    line(&mut m, "/members");
    assert_eq!(m.outbox, [Cmd::Members(GROUP)]);
    assert_eq!(m.outbox[0].text(), "/_members #3");
    let members = format!(
        "[{},{},{}]",
        member(5, "bob", "connected"),
        member(6, "carol", "connected"),
        member(7, "dave", "connected")
    );
    say(
        &mut m,
        &format!(
            r#"{{"type":"groupMembers","group":{{"groupInfo":{},"members":{members}}}}}"#,
            group_info("creator")
        ),
    );
    assert_eq!(m.notice, "3 in the group besides you: “bob”, “carol”, “dave”");
    assert_eq!(m.chats[m.find(here()).unwrap()].members, ["bob", "carol", "dave"]);
    let wrote = |id: i64, who: &str, text: &str| {
        format!(
            r#"{{"chatInfo":{{"type":"group","groupInfo":{}}},"chatItem":{{"chatDir":{{"type":"groupRcv","groupMember":{}}},"meta":{{"itemId":{id},"itemTs":"2026-12-29T10:00:00Z","itemStatus":{{"type":"rcvNew"}}}},"content":{{"msgContent":{{"type":"text","text":"{text}"}}}}}}}}"#,
            group_info("creator"),
            member(if who == "bob" { 5 } else { 6 }, who, "connected")
        )
    };
    say(
        &mut m,
        &format!(
            r#"{{"type":"newChatItems","chatItems":[{},{}]}}"#,
            wrote(40, "bob", "hi all"),
            wrote(41, "carol", "hello bob")
        ),
    );
    let chat = &m.chats[m.find(here()).unwrap()];
    let by: Vec<(&str, &str)> =
        chat.items.iter().map(|i| (i.author.as_str(), i.text.as_str())).collect();
    assert_eq!(by, [("bob", "hi all"), ("carol", "hello bob")]);
}

#[test]
fn leaving_being_removed_and_a_group_ended_close_it_to_messages() {
    let mut m = made();
    say(
        &mut m,
        &format!(
            r#"{{"type":"leftMember","groupInfo":{},"member":{}}}"#,
            group_info("creator"),
            member(5, "bob", "left")
        ),
    );
    assert_eq!((m.notice.as_str(), standing(&m)), ("“bob” left “team”", Standing::Member));
    say(
        &mut m,
        &format!(
            r#"{{"type":"deletedMember","groupInfo":{},"byMember":{},"deletedMember":{},"withMessages":false}}"#,
            group_info("creator"),
            member(1, "me", "creator"),
            member(6, "carol", "removed")
        ),
    );
    assert_eq!(
        (m.notice.as_str(), standing(&m)),
        ("“carol” was removed from “team”", Standing::Member)
    );
    say(
        &mut m,
        &format!(
            r#"{{"type":"deletedMemberUser","groupInfo":{},"member":{},"withMessages":false}}"#,
            group_info("removed"),
            member(5, "bob", "connected")
        ),
    );
    assert_eq!(
        (m.notice.as_str(), standing(&m)),
        ("you were removed from “team”", Standing::Removed)
    );
    assert!(!line(&mut m, "still here?"));
    assert_eq!(m.notice, "you were removed from this group");
    line(&mut m, "/leave");
    assert!(m.outbox.is_empty());
    say(
        &mut m,
        &format!(
            r#"{{"type":"groupDeleted","groupInfo":{},"member":{}}}"#,
            group_info("deleted"),
            member(5, "bob", "connected")
        ),
    );
    assert_eq!(
        (m.notice.as_str(), standing(&m)),
        ("“team” was deleted by its owner", Standing::Ended)
    );
    let mut l = made();
    line(&mut l, "/leave");
    assert_eq!(l.outbox, [Cmd::LeaveGroup(GROUP)]);
    assert_eq!(l.outbox[0].text(), "/_leave #3");
    say(&mut l, &format!(r#"{{"type":"leftMemberUser","groupInfo":{}}}"#, group_info("left")));
    assert_eq!((l.notice.as_str(), standing(&l)), ("you left “team”", Standing::Left));
}

#[test]
fn the_chat_list_keeps_the_place_the_core_gives() {
    let mut m = opened(1, 3);
    let chat = format!(
        r#"{{"chatInfo":{{"type":"group","groupInfo":{}}},"chatItems":[],"chatStats":{{"unreadCount":0}}}}"#,
        group_info("left")
    );
    say(&mut m, &format!(r#"{{"type":"apiChats","chats":[{chat}]}}"#));
    assert_eq!(standing(&m), Standing::Left);
}
