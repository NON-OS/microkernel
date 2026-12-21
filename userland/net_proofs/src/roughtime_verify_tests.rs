// NONOS Operating System (AGPL-3.0-or-later)

//! A Roughtime answer is believed only when every check of section 5.4 of
//! RFC 10049 holds: each test breaks exactly one, on an
//! answer otherwise right, and the answer is refused for that one reason.

use crate::roughtime::request::build;
use crate::roughtime::verify::{verify, Answer, Refusal};
use crate::roughtime_server::{h, Answer as Server};
use nonos_ed25519::KeyPair;

const NONCE: [u8; 32] = [0x5a; 32];

/// One way to break a signed answer.
type Break = Box<dyn Fn(&mut Server)>;

fn setup() -> (Vec<u8>, Server) {
    let key = KeyPair::from_seed([7; 32]).public;
    let request = build(&NONCE, &key);
    let server = Server::to(&request, NONCE);
    (request, server)
}

fn check(request: &[u8], server: &Server) -> Result<Answer, Refusal> {
    verify(&server.bytes(), request, &NONCE, &KeyPair::from_seed([7; 32]).public)
}

#[test]
fn an_answer_alone_in_its_tree_is_believed() {
    let (request, server) = setup();
    assert_eq!(check(&request, &server), Ok(Answer { midp: 1_798_416_000, radi: 3 }));
}

#[test]
fn an_answer_deep_in_a_tree_is_believed_along_its_path() {
    let (request, mut server) = setup();
    let leaf = |n: u8| h(0x00, &[n; 64], &[]);
    let (l0, l1, l2, l3) = (leaf(0), leaf(1), h(0x00, &request, &[]), leaf(3));
    let (n01, n23) = (h(0x01, &l0, &l1), h(0x01, &l2, &l3));
    (server.index, server.path, server.root) = (2, vec![l3, n01], h(0x01, &n01, &n23));
    assert!(check(&request, &server).is_ok());
    server.index = 2 | 4;
    assert_eq!(check(&request, &server), Err(Refusal::Path), "bits of the index left unused");
    server.index = 3;
    assert_eq!(check(&request, &server), Err(Refusal::Path), "the wrong leaf");
}

#[test]
fn each_broken_check_refuses_the_answer_for_its_reason() {
    let (request, base) = setup();
    let cases: Vec<(Refusal, Break)> = vec![
        (Refusal::NotResponse, Box::new(|s| s.ty = 0)),
        (Refusal::OtherNonce, Box::new(|s| s.nonce[0] ^= 1)),
        (Refusal::Delegation, Box::new(|s| s.long_term = KeyPair::from_seed([8; 32]))),
        (Refusal::Version, Box::new(|s| s.ver = 0x8000_000c)),
        (Refusal::Radius, Box::new(|s| s.radi = 0)),
        (Refusal::Window, Box::new(|s| s.midp = s.window.1 + 1)),
        (Refusal::Window, Box::new(|s| s.midp = s.window.0 - 1)),
        (Refusal::Path, Box::new(|s| s.root[31] ^= 1)),
        (Refusal::Path, Box::new(|s| s.path = vec![[0; 32]; 33])),
    ];
    for (want, change) in cases {
        let mut server = Server::to(&request, NONCE);
        change(&mut server);
        assert_eq!(check(&request, &server), Err(want), "{want:?}");
    }
    assert!(check(&request, &base).is_ok());
}

#[test]
fn a_signed_response_changed_after_signing_is_refused() {
    let (request, server) = setup();
    let mut bytes = server.bytes();
    let at = bytes.windows(8).position(|w| w == 1_798_416_000u64.to_le_bytes()).expect("MIDP");
    bytes[at] ^= 1;
    let key = KeyPair::from_seed([7; 32]).public;
    assert_eq!(verify(&bytes, &request, &NONCE, &key), Err(Refusal::Signature));
}

#[test]
fn an_answer_signed_under_the_draft_contexts_is_refused() {
    let (request, mut server) = setup();
    server.contexts.1 = b"RoughTime v1 response signature\0";
    assert_eq!(check(&request, &server), Err(Refusal::Signature));
    server.contexts.0 = b"RoughTime v1 delegation signature\0";
    assert_eq!(check(&request, &server), Err(Refusal::Delegation));
}

#[test]
fn an_answer_to_another_request_is_refused() {
    let (_, server) = setup();
    let other = build(&NONCE, &[1; 32]);
    assert_eq!(check(&other, &server), Err(Refusal::Path));
}

#[test]
fn any_cut_or_flipped_answer_is_refused_without_a_panic() {
    let (request, server) = setup();
    let bytes = server.bytes();
    let key = KeyPair::from_seed([7; 32]).public;
    for end in 0..bytes.len() {
        assert!(verify(&bytes[..end], &request, &NONCE, &key).is_err(), "cut at {end}");
    }
    for at in (0..bytes.len()).step_by(7) {
        let mut b = bytes.clone();
        b[at] ^= 0x80;
        let _ = verify(&b, &request, &NONCE, &key);
    }
}
