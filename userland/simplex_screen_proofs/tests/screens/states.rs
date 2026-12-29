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

//! The models each screen is painted from, built as the window builds its
//! own: from the core's answers and events, read as frames are read.

use simplex_screen_proofs::model::focus::Focus;
use simplex_screen_proofs::model::state::Model;
use simplex_screen_proofs::proto::envelope::incoming;

/// The contacts in the list, the first one open.
const CONTACTS: [(i64, &str, u32); 6] = [
    (7, "bob", 0),
    (8, "carol", 3),
    (9, "dave from the bike club", 0),
    (10, "erin", 1),
    (11, "frank", 0),
    (12, "grace", 12),
];

/// A picture preview as the core sends one: a small PNG, here 96 x 64
/// pixels of sky over a hill, in base64.
fn preview_png() -> String {
    let (w, h) = (96u32, 64u32);
    let px = (0..w * h)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            let hill = 40 + x.abs_diff(48) / 4;
            if y > hill {
                0x2E_7D32
            } else {
                0x90_CAF9 - y * 0x01_0100
            }
        })
        .collect();
    base64(&crate::png::encode(&crate::shot::Shot { w, h, px }))
}

fn base64(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in bytes.chunks(3) {
        let n = c.iter().enumerate().fold(0u32, |n, (i, &b)| n | (b as u32) << (16 - 8 * i));
        for i in 0..4 {
            let pad = i > c.len();
            out.push(if pad { '=' } else { A[(n >> (18 - 6 * i) & 63) as usize] as char });
        }
    }
    out
}

fn say(m: &mut Model, json: &str) {
    let msg = incoming(&format!("{{\"resp\":{json}}}")).unwrap_or_else(|| panic!("{json}"));
    m.apply(msg);
}

fn direct(contact: i64, name: &str) -> String {
    format!(
        r#"{{"type":"direct","contact":{{"contactId":{contact},"profile":{{"displayName":"{name}"}}}}}}"#
    )
}

/// A message: sent by the person when `mine`, at minute `id` of the day.
fn item(id: i64, text: &str, mine: bool) -> String {
    let (dir, status) = if mine { ("directSnd", "sndSent") } else { ("directRcv", "rcvRead") };
    format!(
        r#"{{"chatDir":{{"type":"{dir}"}},"meta":{{"itemId":{id},"itemTs":"2026-12-28T{:02}:{:02}:00Z","itemStatus":{{"type":"{status}"}}}},"content":{{"msgContent":{{"type":"text","text":"{text}"}}}}}}"#,
        (id / 60) % 24,
        id % 60
    )
}

fn with_file(id: i64, name: &str, size: u64, status: &str) -> String {
    item(id, "", false).replace(
        r#""content":"#,
        &format!(r#""file":{{"fileId":{id},"fileName":"{name}","fileSize":{size},"fileStatus":{status}}},"content":"#),
    )
}

fn chat(info: &str, items: &[String], unread: u32) -> String {
    format!(
        r#"{{"chatInfo":{info},"chatItems":[{}],"chatStats":{{"unreadCount":{unread}}}}}"#,
        items.join(",")
    )
}

/// The window with the contacts listed and bob's chat open on `items`.
fn contacts(items: &[String]) -> Model {
    let mut m = Model::new();
    let list: Vec<String> = CONTACTS
        .iter()
        .map(|&(id, name, unread)| {
            chat(&direct(id, name), &[item(id, "see you then", false)], unread)
        })
        .collect();
    say(&mut m, &format!(r#"{{"type":"apiChats","chats":[{}]}}"#, list.join(",")));
    say(&mut m, &format!(r#"{{"type":"apiChat","chat":{}}}"#, chat(&direct(7, "bob"), items, 0)));
    m.outbox.clear();
    m
}

const WORDS: [&str; 8] = [
    "hi",
    "are you around later today?",
    "yes, after six",
    "the train was late again so I will be there a little after seven, sorry",
    "ok",
    "bring the map please, the one with the paths along the river marked in pencil",
    "will do",
    "see you then",
];

/// bob's chat holding two hundred messages, both ways, short and long.
pub fn chat_200() -> Model {
    let items: Vec<String> =
        (1..=200).map(|id| item(id, WORDS[id as usize % WORDS.len()], id % 3 == 0)).collect();
    let mut m = contacts(&items);
    (m.focus, m.compose) = (Focus::Compose, String::from("on my way"));
    m
}

const GROUP: i64 = 3;

fn member(id: i64, name: &str) -> String {
    format!(
        r#"{{"groupMemberId":{id},"groupId":{GROUP},"memberId":"m{id}","memberRole":"member","memberStatus":"connected","localDisplayName":"{name}","memberProfile":{{"displayName":"{name}","fullName":""}}}}"#
    )
}

fn group_info() -> String {
    format!(
        r#"{{"groupId":{GROUP},"localDisplayName":"bike club","groupProfile":{{"displayName":"bike club","fullName":""}},"membership":{}}}"#,
        member(1, "me").replace("connected", "creator")
    )
}

fn member_name(n: i64) -> String {
    format!("rider {n}")
}

/// A group of fifty, its members listed and writing in turn.
pub fn group_50() -> Model {
    let mut m = contacts(&[item(1, "hi", false)]);
    let info = format!(r#"{{"type":"group","groupInfo":{}}}"#, group_info());
    let wrote = |id: i64| {
        let who = 2 + id % 50;
        format!(
            r#"{{"chatDir":{{"type":"groupRcv","groupMember":{}}},"meta":{{"itemId":{id},"itemTs":"2026-12-28T10:{:02}:00Z","itemStatus":{{"type":"rcvRead"}}}},"content":{{"msgContent":{{"type":"text","text":"{}"}}}}}}"#,
            member(who, &member_name(who)),
            id % 60,
            WORDS[id as usize % WORDS.len()]
        )
    };
    let items: Vec<String> = (100..160).map(wrote).collect();
    say(&mut m, &format!(r#"{{"type":"apiChat","chat":{}}}"#, chat(&info, &items, 0)));
    let names: Vec<String> = (2..52).map(|id| member(id, &member_name(id))).collect();
    say(
        &mut m,
        &format!(
            r#"{{"type":"groupMembers","group":{{"groupInfo":{},"members":[{}]}}}}"#,
            group_info(),
            names.join(",")
        ),
    );
    let at =
        m.find(simplex_screen_proofs::proto::chat_ref::ChatRef::group(GROUP)).expect("the group");
    m.select(at);
    m.outbox.clear();
    m
}

/// A picture between two messages.
pub fn picture() -> Model {
    let pic = item(11, "the view from the top", false).replace(
        r#"{"type":"text","text":"the view from the top"}"#,
        &format!(r#"{{"type":"image","text":"the view from the top","image":"data:image/png;base64,{}"}}"#, preview_png()),
    );
    contacts(&[item(10, "made it", false), pic, item(12, "wonderful", true)])
}

/// A file the file server cannot be reached for.
pub fn file_waiting() -> Model {
    let host =
        r#"{"type":"rcvWarning","rcvFileError":{"type":"relay","srvError":{"type":"host"}}}"#;
    contacts(&[
        item(20, "here are the photos", false),
        with_file(21, "photos.zip", 48_000_000, host),
    ])
}

/// A file the file server no longer has.
pub fn file_failed() -> Model {
    let gone = r#"{"type":"rcvError","rcvFileError":{"type":"auth"}}"#;
    contacts(&[item(20, "the report", false), with_file(21, "report.pdf", 1_200_000, gone)])
}

/// No relay can be reached: the anonymity network is not carrying the core.
pub fn no_route() -> Model {
    let mut m = contacts(&[item(1, "hi", false), item(2, "are you there?", true)]);
    say(
        &mut m,
        r#"{"type":"chatCmdError","chatError":{"type":"errorAgent","agentError":{"type":"BROKER","brokerAddress":"smp://x@relay.example","brokerErr":{"type":"NETWORK"}},"agentConnId":""}}"#,
    );
    m
}

/// The core's first start: the person is asked for a name.
pub fn first_name() -> Model {
    let mut m = Model::new();
    m.outbox.clear();
    m.focus = Focus::Name;
    m
}

/// The core up for the first time: no chat and no address yet.
pub fn first_empty() -> Model {
    let mut m = Model::new();
    say(&mut m, r#"{"type":"apiChats","chats":[]}"#);
    m.outbox.clear();
    m
}

/// A one-time invitation the core made, shown with its code: the first
/// thing a person shows the phone across the table.
pub fn first_invite() -> Model {
    use simplex_screen_proofs::model::panel::{Panel, PanelKind};
    let mut m = first_empty();
    let key = "MCowBQYDK2VuAyEA".to_string() + &"q7Zr0Kc3Xv9LmT2pWb8NsYe4Hd6Jf1Ug".repeat(2);
    let link = format!(
        "https://simplex.chat/invitation#/?v=2-7&smp=smp%3A%2F%2F{}%40{}.onion%2F{}%23%2F%3Fv%3D1-3%26dh%3D{}&e2e=v%3D2-3%26x3dh%3D{}%2C{}",
        "u2dS9sG8nMfURyZ8b4mh4ZwRUNdtYNj5XM3hhYAqu0A",
        "o5vmywmrnaxalvz6wi3zicyftgio6psuvyniis6gco6bp6ekl4cqj4id",
        "kLc8Qw3aJ0zx7RtYpV2nB5mH1dF6gE9s",
        key,
        key,
        key
    );
    m.panel = Some(Panel { kind: PanelKind::Invitation, link });
    m
}

/// The chats listed and none of them open: the ways to begin stand where a
/// chat would, with no message field.
pub fn none_open() -> Model {
    let mut m = contacts(&[item(1, "see you then", false)]);
    (m.selected, m.focus) = (None, Focus::List);
    m
}

/// The core's install from the medium or the Marketplace, waited for.
pub fn installing() -> Model {
    let mut m = Model::new();
    m.outbox.clear();
    m
}

/// The core's first start asked a name: the field and why it is asked.
pub fn name_asked() -> Model {
    let mut m = first_name();
    m.asked_name();
    m
}

/// A link handed to the core, its contact not joined yet: waited for over Tor.
pub fn connecting() -> Model {
    let mut m = first_empty();
    m.on_key(simplex_screen_proofs::model::focus::Key::Connect);
    m.insert("https://smp4.simplex.im/i#qwerty");
    m.on_key(simplex_screen_proofs::model::focus::Key::Enter);
    m.outbox.clear();
    m
}

/// A pasted text that is no SimpleX link, refused in the field.
pub fn bad_link() -> Model {
    let mut m = first_empty();
    m.on_key(simplex_screen_proofs::model::focus::Key::Connect);
    m.insert("hello there");
    m.on_key(simplex_screen_proofs::model::focus::Key::Enter);
    m
}

/// The person's own server refused by the core while it was set.
pub fn server_refused() -> Model {
    let mut m = contacts(&[item(1, "hi", false)]);
    // An SMP address is a key, an at sign and the host.
    (m.focus, m.compose) = (Focus::Compose, ["/server smp://k3y", "smp.example.org"].join("@"));
    m.submit();
    say(&mut m, r#"{"type":"serverTestResult","testFailure":null}"#);
    say(
        &mut m,
        r#"{"type":"chatCmdError","chatError":{"type":"error","errorType":{"type":"invalidServer"}}}"#,
    );
    m.outbox.clear();
    m
}

/// The core could not write: its store is full, over a long chat, so the
/// notice's lines push the chat down rather than over it.
pub fn no_room() -> Model {
    let mut m = chat_200();
    say(
        &mut m,
        // As the pinned core answers with its home on a full volume.
        r#"{"type":"chatCmdError","chatError":{"type":"errorStore","storeError":{"type":"dBException","message":"SQLite3 returned ErrorError while attempting to perform step: cannot commit - no transaction is active"}}}"#,
    );
    m
}
