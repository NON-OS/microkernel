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

//! Reading a `resp` object into a `Resp`.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::chat::{chat, chat_item, ChatItem};
use super::chat_ref::{self, ChatRef};
use super::clean;
use super::error::{agent, error};
use super::item::item;
use super::json::Value;
use super::link::{address, link_in};
use super::resp::Resp;

fn items(v: &Value, many: &str, one: &str) -> Vec<ChatItem> {
    let one = chat_item(v.get(one));
    v.get(many).items().iter().filter_map(chat_item).chain(one).collect()
}

fn connected(v: &Value) -> Option<Resp> {
    let c = v.get("contact");
    let chat = ChatRef::direct(c.get("contactId").int()?);
    let name = c.at(&["profile", "displayName"]).str().or(c.get("localDisplayName").str());
    Some(Resp::Connected { chat, name: clean::name(name.unwrap_or("")) })
}

fn request(v: &Value) -> Option<Resp> {
    let r = v.get("contactRequest");
    let name = r.at(&["profile", "displayName"]).str().or(r.get("localDisplayName").str());
    Some(Resp::Request { id: r.get("contactRequestId").int()?, name: clean::name(name?) })
}

fn deleted(v: &Value) -> Resp {
    let one = |d: &Value| {
        let gone = d.get("deletedChatItem");
        let (chat, _) = chat_ref::chat_info(gone.get("chatInfo"))?;
        let id = gone.at(&["chatItem", "meta", "itemId"]).int()?;
        Some((chat, id, item(d.at(&["toChatItem", "chatItem"]))))
    };
    let by_peer = *v.get("byUser") == Value::Bool(false) && *v.get("timed") != Value::Bool(true);
    Resp::Deleted(v.get("chatItemDeletions").items().iter().filter_map(one).collect(), by_peer)
}

fn group_deleted(v: &Value) -> Option<Resp> {
    let id = v.at(&["groupInfo", "groupId"]).int()?;
    let ids = v.get("chatItemIDs").items().iter().filter_map(Value::int).collect();
    Some(Resp::GroupDeleted(ChatRef::group(id), ids))
}

fn contact(v: &Value) -> Option<(ChatRef, String)> {
    let c = v.get("contact");
    let name = c.at(&["profile", "displayName"]).str().or(c.get("localDisplayName").str());
    Some((ChatRef::direct(c.get("contactId").int()?), clean::name(name.unwrap_or(""))))
}

fn server_test(v: &Value) -> Resp {
    let f = v.get("testFailure");
    if *f == Value::Null {
        return Resp::ServerTest { passed: true, why: String::new() };
    }
    let step = f.get("testStep").str().unwrap_or("a step");
    let error = agent(f.get("testError")).unwrap_or_default();
    Resp::ServerTest { passed: false, why: clean::words(&format!("{step} {error}")) }
}

pub fn resp(v: &Value) -> Option<Resp> {
    let kind = v.get("type").str()?;
    if let Some(e) = super::group::event(kind, v) {
        return Some(Resp::Group(e));
    }
    Some(match kind {
        "apiChats" => Resp::Chats(v.get("chats").items().iter().filter_map(chat).collect()),
        "apiChat" => Resp::Chat(chat(v.get("chat"))?),
        "newChatItems" | "newChatItem" => Resp::NewItems(items(v, "chatItems", "chatItem")),
        "chatItemStatusUpdated" | "chatItemsStatusesUpdated" => {
            Resp::Status(items(v, "chatItems", "chatItem"))
        }
        "receivedContactRequest" => request(v)?,
        "contactConnected" => connected(v)?,
        "userContactLink" => Resp::Address(address(v)?),
        "userContactLinkCreated" => Resp::Address(link_in(v, "connLinkContact", "connReqContact")?),
        "invitation" => Resp::Invitation(link_in(v, "connLinkInvitation", "connReqInvitation")?),
        "sentConfirmation" | "sentInvitation" => Resp::Connecting,
        "connectionPlan" => Resp::NotConnected {
            group: v.at(&["connectionPlan", "type"]).str() == Some("groupLink"),
        },
        "contactAlreadyExists" => Resp::NotConnected { group: false },
        "chatItemsDeleted" => deleted(v),
        "groupChatItemsDeleted" => group_deleted(v)?,
        "contactDeleted" => Resp::ChatDeleted(contact(v)?.0),
        "contactDeletedByContact" => {
            let (chat, name) = contact(v)?;
            Resp::LeftBy { chat, name }
        }
        "rcvFileAccepted" | "rcvFileStart" | "rcvFileComplete" => {
            Resp::Updated(items(v, "chatItems", "chatItem"))
        }
        "rcvFileError" | "rcvFileWarning" | "sndFileError" | "sndFileWarning" => {
            Resp::Updated(items(v, "chatItems", "chatItem_"))
        }
        "serverTestResult" => server_test(v),
        "cmdOk" | "chatCleared" | "acceptingContactRequest" => Resp::Ok,
        "chatCmdError" | "chatError" => Resp::Error(clean::words(&error(v))),
        other => Resp::Other(clean::words(other)),
    })
}
