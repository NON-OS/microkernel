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
//! The client reads a RECV reply as net.sockets frames it: nothing queued
//! on an open stream is zero bytes, not a failed socket, so a TLS session
//! waiting on its first answer keeps waiting.

use crate::protocol::{
    E_NO_TRANSPORT, E_RX_EMPTY, MAGIC, OP_CLOSE, OP_CONNECT_HOST, OP_RECV, OP_SEND, OP_SOCKET,
};
use crate::server::parse_req::HDR_LEN;
use crate::socket_client::constants as client;
use crate::socket_client::error::SocketError;
use crate::socket_client::reply::recv_reply;

fn reply(errno: u16, body: &[u8]) -> Vec<u8> {
    let mut rx = Vec::new();
    rx.extend_from_slice(&MAGIC.to_le_bytes());
    rx.extend_from_slice(&1u16.to_le_bytes());
    rx.extend_from_slice(&8u16.to_le_bytes());
    rx.extend_from_slice(&errno.to_le_bytes());
    rx.extend_from_slice(&[0; 6]);
    rx.extend_from_slice(&(body.len() as u32).to_le_bytes());
    rx.extend_from_slice(body);
    rx
}

fn read(rx: &[u8], room: usize) -> (Result<usize, SocketError>, Vec<u8>) {
    let mut out = vec![0u8; room];
    let got = recv_reply(rx, rx.len() as i64, &mut out);
    (got, out)
}

#[test]
fn the_client_frames_with_the_numbers_the_service_reads() {
    assert_eq!(client::SOCKETS_MAGIC, MAGIC);
    assert_eq!(client::HDR_LEN, HDR_LEN);
    assert_eq!(client::E_RX_EMPTY, E_RX_EMPTY);
    let ops = [client::OP_SOCKET, client::OP_SEND, client::OP_RECV, client::OP_CLOSE];
    assert_eq!(ops, [OP_SOCKET, OP_SEND, OP_RECV, OP_CLOSE]);
    assert_eq!(client::OP_CONNECT_HOST, OP_CONNECT_HOST);
    // The service matches these two as numbers (handlers/socket.rs).
    assert_eq!((client::SOCKET_FAMILY_IP4, client::SOCKET_KIND_STREAM), (4, 1));
}

#[test]
fn nothing_queued_yet_reads_as_zero_bytes() {
    assert_eq!(read(&reply(E_RX_EMPTY, &[]), 64).0, Ok(0));
}

#[test]
fn bytes_that_arrived_are_copied() {
    let (got, out) = read(&reply(0, b"hello"), 64);
    assert_eq!(got, Ok(5));
    assert_eq!(&out[..5], b"hello");
}

#[test]
fn a_gone_transport_is_still_refused() {
    assert_eq!(read(&reply(E_NO_TRANSPORT, &[]), 64).0, Err(SocketError::Refused));
}

#[test]
fn a_claim_past_the_bytes_takes_only_what_arrived() {
    let mut rx = reply(0, b"abc");
    rx[16..20].copy_from_slice(&4096u32.to_le_bytes());
    assert_eq!(read(&rx, 64).0, Ok(3));
}

#[test]
fn no_more_than_the_room_is_taken() {
    assert_eq!(read(&reply(0, b"abcdef"), 2).0, Ok(2));
}

#[test]
fn a_short_frame_or_wrong_magic_is_refused() {
    let rx = reply(0, b"abc");
    let mut out = [0u8; 8];
    assert_eq!(recv_reply(&rx, 19, &mut out), Err(SocketError::Protocol));
    let mut bad = rx.clone();
    bad[0] ^= 1;
    assert_eq!(read(&bad, 8).0, Err(SocketError::Protocol));
}
