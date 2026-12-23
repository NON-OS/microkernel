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

//! The HCI side of the bt_wire target: a packet read as a command and an
//! event, each event read by its code and each LE meta event by its own.

use nonos_bt_wire::hci::data_length::MaxDataLength;
use nonos_bt_wire::hci::directed::directed_reports;
use nonos_bt_wire::hci::event_code::*;
use nonos_bt_wire::hci::le_meta::{split, LeConnectionComplete, LeLtkRequest};
use nonos_bt_wire::hci::reports::{adv_reports, completed_packets};
use nonos_bt_wire::hci::{
    parse_command, parse_event, CommandComplete, CommandStatus, DisconnectionComplete,
    EncryptionChange,
};

/// One packet read as an HCI command and event, and each event by its code.
pub fn event(packet: &[u8]) {
    let _ = parse_command(packet);
    let Ok(e) = parse_event(packet) else { return };
    assert_eq!(e.params.len() + 2, packet.len());
    let p = e.params;
    match e.code {
        COMMAND_COMPLETE => {
            if let Ok(c) = CommandComplete::parse(p) {
                let _ = c.ret.split_first().map(|(_, ret)| MaxDataLength::parse(ret));
            }
        }
        COMMAND_STATUS => drop(CommandStatus::parse(p)),
        DISCONNECTION_COMPLETE => drop(DisconnectionComplete::parse(p)),
        ENCRYPTION_CHANGE => drop(EncryptionChange::parse(p)),
        NUMBER_OF_COMPLETED_PACKETS => {
            if let Ok(list) = completed_packets(p) {
                assert_eq!(list.len(), usize::from(p[0]));
            }
        }
        LE_META => le_meta(p),
        _ => {}
    }
}

/// An LE meta event by its subevent code.
fn le_meta(p: &[u8]) {
    let Ok((code, sub)) = split(p) else { return };
    match code {
        LE_CONNECTION_COMPLETE => drop(LeConnectionComplete::parse(sub)),
        LE_LTK_REQUEST => drop(LeLtkRequest::parse(sub)),
        LE_ADVERTISING_REPORT => {
            if let Ok(list) = adv_reports(sub) {
                assert_eq!(list.len(), usize::from(sub[0]));
                assert!(list.iter().all(|r| r.data.len() <= 31));
            }
        }
        LE_DIRECTED_ADVERTISING_REPORT => {
            if let Ok(list) = directed_reports(sub) {
                assert_eq!(list.len(), usize::from(sub[0]));
            }
        }
        _ => {}
    }
}
