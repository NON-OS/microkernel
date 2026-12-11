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

//! OPENED and PURCHASED: a receipt is read only for its own transaction,
//! and what one host proves stands only once a second proves the same.

use core::cell::Cell;

use nonos_settle_proto::*;

const TX: [u8; 32] = [0xcc; 32];

fn receipt(status: &str, tx: &str) -> String {
    let log = format!(
        "{{\"address\":\"0x{a}\",\"topics\":[\"0x{t}\"],\"data\":\"0x01\",\"blockNumber\":\"0x9\",\"transactionHash\":\"0x{tx}\",\"removed\":false}}",
        a = "aa".repeat(20),
        t = "0a".repeat(32),
    );
    format!("{{\"id\":1,\"result\":{{\"transactionHash\":\"0x{tx}\",\"status\":\"{status}\",\"logs\":[{log}]}}}}")
}

#[test]
fn a_receipt_is_read_only_for_its_own_mined_transaction() {
    let ok = receipt("0x1", &"cc".repeat(32));
    let logs = receipt_logs(ok.as_bytes(), &TX).unwrap();
    assert_eq!((logs.len(), logs[0].address), (1, [0xaa; 20]));
    let upper = receipt("0x1", &"CC".repeat(32));
    assert!(receipt_logs(upper.as_bytes(), &TX).is_ok(), "a hash in capitals");
    let other = receipt("0x1", &"cd".repeat(32));
    assert_eq!(receipt_logs(other.as_bytes(), &TX).err(), Some(EAGAIN), "another transaction");
    assert_eq!(receipt_logs(b"{\"id\":1,\"result\":null}", &TX).err(), Some(EAGAIN));
    let reverted = receipt("0x0", &"cc".repeat(32));
    assert_eq!(receipt_logs(reverted.as_bytes(), &TX).err(), Some(ENOENT));
    let cut = &ok[..ok.find("]}}").unwrap()];
    assert_eq!(receipt_logs(cut.as_bytes(), &TX).err(), Some(EPROTO), "logs never closed");
}

#[test]
fn a_proof_stands_only_when_a_second_host_proves_the_same() {
    assert_eq!(confirmed(Ok(7), || Ok(7)), Ok(7));
    assert_eq!(confirmed(Ok(7), || Ok(8)), Err(EIO), "another event");
    assert_eq!(confirmed(Ok(7), || Err(ENOENT)), Err(EIO), "no event there");
    assert_eq!(confirmed(Ok(7), || Err(EAGAIN)), Err(EAGAIN), "not mined there yet");
    assert_eq!(confirmed(Ok(7), || Err(ENETDOWN)), Err(ENETDOWN), "no route");
}

#[test]
fn the_second_host_is_asked_only_after_the_first_proves() {
    let asked = Cell::new(false);
    let second = || {
        asked.set(true);
        Ok(7)
    };
    assert_eq!(confirmed(Err(EAGAIN), second), Err(EAGAIN));
    assert!(!asked.get());
    assert_eq!(confirmed(Err::<u8, _>(ENOENT), || Ok(7)), Err(ENOENT));
}
