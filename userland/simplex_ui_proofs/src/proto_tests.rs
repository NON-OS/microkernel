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

//! Commands as the core reads them, and the recorded chat list.

use crate::fixture::recorded;
use crate::proto::chat_ref::{ChatKind, ChatRef};
use crate::proto::cmd::Cmd;
use crate::proto::frame::frame;
use crate::proto::item::clock;
use crate::proto::json::parse;
use crate::proto::resp::Resp;
use crate::proto::status::Status;

#[test]
fn commands_read_as_the_api_writes_them() {
    let group = ChatRef { kind: ChatKind::Group, id: 3 };
    assert_eq!(Cmd::Network.text(), "/network socks=on host-mode=public timeout=15");
    assert_eq!(Cmd::Chats.text(), "/_get chats 1 pcc=on");
    assert_eq!(Cmd::Chat(ChatRef::direct(2)).text(), "/_get chat @2 count=50");
    assert_eq!(Cmd::Read(group).text(), "/_read chat #3");
    assert_eq!(Cmd::Connect("https://x/a#b".into()).text(), "/_connect 1 https://x/a#b");
    assert_eq!(Cmd::Invite.text(), "/_connect 1");
    assert_eq!(Cmd::ShowAddress.text(), "/_show_address 1");
    assert_eq!(Cmd::MakeAddress.text(), "/_address 1");
    assert_eq!(Cmd::Accept(4).text(), "/_accept 4");
    let send = Cmd::Send(ChatRef::direct(2), "say \"hi\"".into()).text();
    assert_eq!(send, r#"/_send @2 json [{"msgContent":{"type":"text","text":"say \"hi\""}}]"#);
    let f = parse(&frame(9, &send)).unwrap();
    assert_eq!(f.get("corrId").str(), Some("9"));
    assert_eq!(f.get("cmd").str(), Some(send.as_str()));
}

#[test]
fn the_chat_list_reads_names_last_items_and_unread_counts() {
    let Resp::Chats(chats) = recorded("/_get chats 1 pcc=on") else { panic!() };
    let names: Vec<_> = chats.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["alice", "relay ops", "bob"]);
    assert_eq!(chats[0].chat, ChatRef::direct(2));
    assert_eq!(chats[1].chat, ChatRef { kind: ChatKind::Group, id: 1 });
    assert_eq!((chats[0].unread, chats[1].unread, chats[2].unread), (2, 1, 0));
    let last = &chats[0].items[0];
    assert_eq!((last.id, last.sent, last.status), (13, false, Status::Unread));
    assert_eq!(clock(&last.ts), "09:12");
    assert_eq!(chats[1].items[0].author, "eli");
    assert_eq!(chats[2].items[0].status, Status::Sent);
}

#[test]
fn the_core_is_told_its_network_first_and_it_is_one_tor_can_carry() {
    let m = crate::model::state::Model::new();
    assert_eq!(m.outbox.first(), Some(&Cmd::Network), "before the chats are asked for");
    let net = Cmd::Network.text();
    let words: Vec<_> = net.split(' ').collect();
    assert_eq!(words[0], "/network");
    assert!(words.contains(&"socks=on"), "the SOCKS endpoint at 127.0.0.1:9050");
    assert!(words.contains(&"host-mode=public"), "never a Tor .onion host");
    assert!(!net.contains("smp-web-port"), "443 for preset relays, their own port for others");
    assert!(!net.contains("smp-proxy"), "private routing left as the core has it");
    assert!(matches!(recorded(&net), Resp::Other(_)), "its answer changes nothing shown");
}

/// A message the core is still trying to deliver, its relay or contact away
/// for now (`sndWarning`), is said as waiting, not as not sent: the core
/// sends it once they are back. A refused one is not sent.
#[test]
fn a_message_on_its_way_reads_as_waiting_and_a_refused_one_as_not_sent() {
    use crate::proto::json::parse;
    use crate::proto::status::Status;
    let read = |s: &str| Status::from_json(&parse(s).unwrap());
    let waiting = read(
        r#"{"type":"sndWarning","agentError":{"type":"BROKER","brokerErr":{"type":"TIMEOUT"}}}"#,
    );
    assert_eq!(waiting, Status::Waiting);
    assert_eq!(waiting.label(), "not sent yet, trying again");
    for refused in
        [r#"{"type":"sndErrorAuth"}"#, r#"{"type":"sndError","agentError":{"type":"SMP"}}"#]
    {
        assert_eq!(read(refused), Status::Failed, "{refused}");
        assert_eq!(read(refused).label(), "not sent");
    }
    assert_eq!(read(r#"{"type":"sndSent","sndProgress":"complete"}"#).label(), "sent");
}

/// A receipt is what the contact's client said: one whose hash is not that
/// of the message sent still says it arrived, never that it was not sent,
/// and a sent state this window does not know is said as not known.
#[test]
fn a_receipt_is_said_as_it_came_and_an_unknown_state_as_unknown() {
    use crate::proto::json::parse;
    use crate::proto::status::Status;
    let read = |s: &str| Status::from_json(&parse(s).unwrap());
    let unlike =
        read(r#"{"type":"sndRcvd","msgRcptStatus":"badMsgHash","sndProgress":"complete"}"#);
    assert_eq!(unlike, Status::DeliveredUnlike);
    assert_eq!(unlike.label(), "delivered, but their copy does not match");
    let ok = read(r#"{"type":"sndRcvd","msgRcptStatus":"ok","sndProgress":"complete"}"#);
    assert_eq!(ok.label(), "delivered");
    let new = read(r#"{"type":"sndSomethingLater"}"#);
    assert_eq!(new, Status::Unknown);
    assert_eq!(new.label(), "delivery not known");
    assert_eq!(read(r#"{"type":"rcvRead"}"#).label(), "", "a received one shows none");
    for s in [unlike, ok, new] {
        assert_ne!(s.label(), "not sent");
    }
}

/// A phone has a call button, and a contact may press it: the window takes
/// no call, and says so in the chat instead of the core's bare word.
#[test]
fn a_call_from_the_other_side_says_calls_do_not_work_here() {
    use crate::model::says::NO_CALLS;
    use crate::proto::item::item;
    let call = r#"{"chatDir":{"type":"directRcv"},"meta":{"itemId":7,"itemTs":"2026-12-29T10:00:00Z","itemText":"incoming call: accepted","itemStatus":{"type":"rcvNew"}},"content":{"type":"rcvCall","status":"pending","duration":0}}"#;
    let got = item(&parse(call).unwrap()).unwrap();
    assert_eq!(got.text, NO_CALLS);
    let text = r#"{"chatDir":{"type":"directRcv"},"meta":{"itemId":8,"itemTs":"2026-12-29T10:00:00Z","itemText":"hi","itemStatus":{"type":"rcvNew"}},"content":{"type":"rcvMsgContent","msgContent":{"type":"text","text":"hi"}}}"#;
    assert_eq!(item(&parse(text).unwrap()).unwrap().text, "hi");
}
