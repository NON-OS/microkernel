// NONOS Operating System (AGPL-3.0-or-later)

//! Nothing the WebSocket layer of a gateway link writes reaches the socket
//! but as a record of the TLS session of its stream: with no session, a
//! write and a read are refused and nothing is sent, and the WebSocket code
//! itself has no way to the socket but the wire. The session here marks its
//! records, so a byte written in the clear would show.

use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::Mutex;

use crate::gateway_client::wire;
use crate::protocol::E_GATEWAY_PROTO;
use crate::tcp_client::{written, QUEUED};
use nonos_tls::{APPLICATION, HANDSHAKE, REFUSE};

/// The open tests share the refusal switch of the peer.
static PEER: Mutex<()> = Mutex::new(());

const UPGRADE: &[u8] = b"GET / HTTP/1.1\r\nHost: gw.example.net:9001\r\nUpgrade: websocket\r\n\r\n";

#[test]
fn without_tls_a_write_is_refused_and_nothing_is_sent() {
    assert_eq!(wire::send_all(0, 101, UPGRADE), Err(E_GATEWAY_PROTO));
    assert!(written(101).is_empty());
}

#[test]
fn without_tls_a_read_is_refused_and_takes_nothing() {
    QUEUED.lock().unwrap().push((102, b"HTTP/1.1 101".to_vec()));
    assert_eq!(wire::recv(0, 102, &mut [0u8; 64]), Err(E_GATEWAY_PROTO));
    assert!(QUEUED.lock().unwrap().iter().any(|(h, _)| *h == 102), "left on the socket");
}

#[test]
fn a_refused_handshake_leaves_no_way_to_the_socket() {
    let _peer = PEER.lock().unwrap();
    REFUSE.store(true, Ordering::SeqCst);
    let opened = wire::open(0, 103, b"gw.example.net");
    REFUSE.store(false, Ordering::SeqCst);
    assert!(opened.is_err(), "a refused handshake opens nothing");
    assert_eq!(wire::send_all(0, 103, UPGRADE), Err(E_GATEWAY_PROTO));
    let sent = written(103);
    assert_eq!(sent.len(), 1, "the hello alone");
    assert_eq!(sent[0][0], HANDSHAKE);
}

#[test]
fn after_open_every_byte_leaves_as_a_record_of_the_session() {
    let _peer = PEER.lock().unwrap();
    wire::open(0, 104, b"gw.example.net").expect("opens");
    wire::send_all(0, 104, UPGRADE).expect("sends");
    let sent = written(104);
    assert_eq!(sent[0][0], HANDSHAKE, "TLS before anything else");
    assert_eq!(sent[1][0], APPLICATION);
    assert_eq!(&sent[1][1..], UPGRADE);
    assert!(sent.iter().all(|w| !w.starts_with(b"GET")), "no request in the clear");

    QUEUED.lock().unwrap().push((104, b"abcdef".to_vec()));
    let mut out = [0u8; 4];
    assert_eq!(wire::recv(0, 104, &mut out), Ok(4));
    assert_eq!(&out, b"abcd");
    assert_eq!(wire::recv(0, 104, &mut out), Ok(2), "the rest kept for the next read");
    assert_eq!(&out[..2], b"ef");

    wire::close(104);
    assert_eq!(wire::send_all(0, 104, UPGRADE), Err(E_GATEWAY_PROTO), "forgotten on close");
}

fn rust_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("reads the capsule source") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn the_websocket_code_reaches_the_socket_only_through_the_wire() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../capsule_net_nym/src/gateway_client");
    let mut files = Vec::new();
    rust_files(&src.join("ws"), &mut files);
    assert!(files.len() > 5, "the WebSocket sources are where they were");
    for file in &files {
        let text = std::fs::read_to_string(file).expect("reads");
        assert!(!text.contains("tcp_client"), "{} reaches the socket", file.display());
    }
    let wire = std::fs::read_to_string(src.join("wire.rs")).expect("reads");
    let io = wire.find("impl Io for Socket").expect("the session socket");
    let io_end = io + wire[io..].find("\n}\n").expect("its end");
    for (at, _) in wire.match_indices("tcp_client::") {
        assert!(at > io && at < io_end, "the wire reaches the socket outside the session");
    }
}
