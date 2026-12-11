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

//! The calls to the desktop shell, on its NDSH frame: the list, a launch by
//! label, and with scene-direct a scene request line. A reply is a status
//! word and then the body nonos_launch_proto reads; its readers refuse a
//! malformed body whole.

use alloc::vec;
use alloc::vec::Vec;

use nonos_app_skeleton::discover::lookup_service;
use nonos_app_skeleton::wire::{call_payload, HDR_LEN};
use nonos_launch_proto::{read_launch_reply, read_list_reply, Kind, Status};
use nonos_launch_proto::{LAUNCH_REPLY_MAX, LIST_REPLY_MAX, OP_LAUNCH, OP_LAUNCH_LIST};

use super::Room;

// Hand-synced with desktop_shell protocol::{MAGIC, E_PERM}, as
// term/handed/ask.rs is.
const NDSH: u32 = 0x4E44_5348;
const E_PERM: i32 = -1;
/// The scene op of desktop_shell, built with scene-direct there as here.
#[cfg(feature = "scene-direct")]
const OP_SCENE: u16 = 0x0017;

/// The body of the reply after the status word, or why there is none.
fn call(op: u16, body: &[u8], room: usize) -> Result<Vec<u8>, &'static str> {
    // A signed status: 0 is an answer, a negative one an errno and no body.
    match answer(op, body, room)? {
        (0, rest) => Ok(rest),
        (E_PERM, _) => Err("the desktop shell answers only a Terminal window on its desktop"),
        _ => Err("the desktop shell refused the request"),
    }
}

/// The status word of the reply and the body after it.
fn answer(op: u16, body: &[u8], room: usize) -> Result<(i32, Vec<u8>), &'static str> {
    let shell = lookup_service(b"desktop_shell").ok_or("the desktop shell is not running")?;
    let mut rx = vec![0u8; HDR_LEN + 4 + room];
    let n = call_payload(shell.port, NDSH, op, 1, body, &mut rx)
        .map_err(|_| "the desktop shell did not answer")?;
    let reply = rx.get(HDR_LEN..n).ok_or("the answer of the desktop shell was cut short")?;
    let (status, rest) =
        reply.split_at_checked(4).ok_or("the answer of the desktop shell was cut short")?;
    Ok((i32::from_le_bytes([status[0], status[1], status[2], status[3]]), rest.to_vec()))
}

/// Send one scene request line (OP_SCENE); the shell answers a status alone.
#[cfg(feature = "scene-direct")]
pub fn scene(line: &[u8]) -> Result<i32, &'static str> {
    answer(OP_SCENE, line, 0).map(|(status, _)| status)
}

pub fn list() -> Result<Vec<Room>, &'static str> {
    let body = call(OP_LAUNCH_LIST, &[], LIST_REPLY_MAX)?;
    let reply =
        read_list_reply(&body, None).map_err(|_| "the desktop shell's list did not read")?;
    let room = |e: nonos_launch_proto::Entry| Room {
        kind: match e.kind {
            Kind::App => 1,
            Kind::Tool => 2,
            Kind::Installed => 3,
        },
        open: e.open,
        label: e.label.to_vec(),
    };
    Ok(reply.entries().map(room).collect())
}

/// Open `label`; the words of the shell, and whether it opened or came forward.
pub fn launch(label: &[u8]) -> Result<(bool, Vec<u8>), &'static str> {
    // Typed by the person in this Terminal, which holds focus: the app it
    // opens may take focus once (refused when the Terminal does not hold it).
    let _ = nonos_app_skeleton::clients::wm::focus_pass();
    let body = call(OP_LAUNCH, label, LAUNCH_REPLY_MAX)?;
    let (status, words) =
        read_launch_reply(&body).map_err(|_| "the desktop shell's answer did not read")?;
    Ok((matches!(status, Status::Opened | Status::Raised), words.to_vec()))
}
