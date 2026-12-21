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

//! Any bytes as the reply a USB host sends the hub driver, through the
//! driver's own wire call, mounted by path, over a usb_hub_proofs host that
//! answers with them: a reply too short, under another magic or naming a
//! payload it does not hold is refused, and the data handed back is the
//! reply's own, never past its payload or the room it is put in.

#![no_main]

use libfuzzer_sys::fuzz_target;
#[path = "../../../capsule_driver_usb_hub/src/wire.rs"]
mod wire;

use wire::{call, E_IO, HDR_LEN, OP_PORT_STATUS};

const MAGIC: [u8; 4] = 0x4E58_4843u32.to_le_bytes();
const REPLY_CAP: usize = HDR_LEN + 4 + 4 + 16 * 255;

fuzz_target!(|data: &[u8]| {
    let Some((h, reply)) = data.split_first_chunk::<2>() else { return };
    nonos_libc::set_reply(reply.to_vec());
    let mut room = vec![0u8; usize::from(u16::from_le_bytes(*h)) % 600];
    let (status, have) = call(1, OP_PORT_STATUS, &[0u8; 4], &mut room);
    let got = reply.len().min(REPLY_CAP);
    let whole = got >= HDR_LEN + 4 && reply[..4] == MAGIC;
    let payload = whole.then(|| u32::from_le_bytes(reply[16..20].try_into().unwrap()) as usize);
    match payload.filter(|&p| p >= 4 && p <= got - HDR_LEN) {
        None => assert_eq!((status, have), (E_IO, 0), "a reply that does not hold is refused"),
        Some(p) => {
            assert_eq!(status, i32::from_le_bytes(reply[20..24].try_into().unwrap()));
            assert_eq!(have, (p - 4).min(room.len()), "never past the payload or the room");
            assert_eq!(&room[..have], &reply[HDR_LEN + 4..HDR_LEN + 4 + have]);
        }
    }
});
