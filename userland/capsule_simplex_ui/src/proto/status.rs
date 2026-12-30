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

//! An item's delivery status, from `meta.itemStatus`.

use super::json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Sent by us, not yet taken by a relay.
    Sending,
    /// Taken by a relay.
    Sent,
    /// Not taken yet, and the core tries again by itself: the relay or the
    /// contact is away (the core's `sndWarning`).
    Waiting,
    /// The contact's client said it arrived.
    Delivered,
    /// The contact's client said it arrived, but its copy's hash is not that
    /// of the message sent (the core's `sndRcvd` with `badMsgHash`).
    DeliveredUnlike,
    /// The relay or the contact refused it.
    Failed,
    /// Received and not yet read here.
    Unread,
    /// Received and read.
    Read,
    /// Sent by us, in a state this window does not know: said as such.
    Unknown,
}

impl Status {
    pub fn from_json(status: &Value) -> Status {
        match status.get("type").str().unwrap_or("") {
            "sndNew" => Status::Sending,
            "sndSent" => Status::Sent,
            "sndRcvd" => match status.get("msgRcptStatus").str() {
                Some("badMsgHash") => Status::DeliveredUnlike,
                _ => Status::Delivered,
            },
            "sndWarning" => Status::Waiting,
            "sndErrorAuth" | "sndError" => Status::Failed,
            "rcvNew" => Status::Unread,
            t if t.starts_with("snd") => Status::Unknown,
            _ => Status::Read,
        }
    }

    /// The words under a sent bubble; a received one shows none.
    pub fn label(self) -> &'static str {
        match self {
            Status::Sending => "sending",
            Status::Sent => "sent",
            Status::Waiting => "not sent yet, trying again",
            Status::Delivered => "delivered",
            Status::DeliveredUnlike => "delivered, but their copy does not match",
            Status::Failed => "not sent",
            Status::Unknown => "delivery not known",
            Status::Unread | Status::Read => "",
        }
    }
}
