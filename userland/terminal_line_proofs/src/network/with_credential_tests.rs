// NONOS Operating System (AGPL-3.0-or-later)
//! `git push` and a remote that wants a credential: the keyring is asked
//! only after a 401, once a transfer; the header goes into the request
//! after its request line and nowhere else; a credential the remote refuses
//! is never sent again; no other status, a redirect included, is retried;
//! and the person is told only where to act.

use std::cell::RefCell;

use nonos_git::TransportError;
use nonos_gitcred::client::{basic, released, Secret};
use nonos_gitcred::wire;

use crate::with_credential::{Credential, Sent, REFUSED_CREDENTIAL, WANTS_CREDENTIAL};

const GET: &[u8] = b"GET /o/r.git/info/refs?service=git-receive-pack HTTP/1.1\r\nHost: h\r\n\r\n";
const AUTHED: &[u8] = b"GET /o/r.git/info/refs?service=git-receive-pack HTTP/1.1\r\nAuthorization: Basic YWRhOnRvaw==\r\nHost: h\r\n\r\n";

fn header() -> Option<Secret> {
    let mut r = Vec::new();
    r.extend_from_slice(&1u32.to_le_bytes());
    r.extend_from_slice(&0i32.to_le_bytes());
    wire::put_short(&mut r, b"ada").unwrap();
    wire::put_long(&mut r, b"tok").unwrap();
    Some(basic(&released(&r, 1).ok()?))
}

/// A remote that answers from `answers` in turn, recording each request.
struct Remote {
    answers: RefCell<Vec<Sent>>,
    seen: RefCell<Vec<Vec<u8>>>,
}

impl Remote {
    fn new(mut answers: Vec<Sent>) -> Remote {
        answers.reverse();
        Remote { answers: RefCell::new(answers), seen: RefCell::new(Vec::new()) }
    }
    fn send(&self, bytes: &[u8]) -> Sent {
        self.seen.borrow_mut().push(bytes.to_vec());
        self.answers.borrow_mut().pop().expect("no more answers")
    }
    fn seen(&self) -> Vec<Vec<u8>> {
        self.seen.borrow().clone()
    }
}

fn body() -> Sent {
    Ok(Ok(b"pack".to_vec()))
}

#[test]
fn a_remote_that_answers_is_never_sent_a_credential_and_the_keyring_is_not_asked() {
    let remote = Remote::new(vec![body()]);
    let mut c = Credential::new();
    let mut refused = None;
    let got = c.send(GET, &mut refused, |b| remote.send(b), || panic!("asked"));
    assert_eq!(got, Ok(b"pack".to_vec()));
    assert_eq!(remote.seen(), vec![GET.to_vec()]);
    assert_eq!(refused, None);
}

#[test]
fn a_401_asks_once_then_every_later_request_carries_the_header() {
    let remote = Remote::new(vec![Ok(Err(401)), body(), body(), body()]);
    let mut c = Credential::new();
    let mut refused = None;
    let asks = RefCell::new(0);
    let ask = || {
        *asks.borrow_mut() += 1;
        header()
    };
    assert_eq!(c.send(GET, &mut refused, |b| remote.send(b), ask), Ok(b"pack".to_vec()));
    assert_eq!(remote.seen(), vec![GET.to_vec(), AUTHED.to_vec()]);
    for _ in 0..2 {
        let got = c.send(GET, &mut refused, |b| remote.send(b), || panic!("asked again"));
        assert_eq!(got, Ok(b"pack".to_vec()));
    }
    assert_eq!(remote.seen()[2..], [AUTHED.to_vec(), AUTHED.to_vec()]);
    assert_eq!(*asks.borrow(), 1);
    assert_eq!(refused, None);
}

#[test]
fn no_credential_released_says_where_to_add_one_and_the_keyring_is_not_asked_again() {
    let remote = Remote::new(vec![Ok(Err(401)), Ok(Err(401))]);
    let mut c = Credential::new();
    let mut refused = None;
    let got = c.send(GET, &mut refused, |b| remote.send(b), || None);
    assert_eq!(got, Err(TransportError::Status(401)));
    assert_eq!(refused, Some(WANTS_CREDENTIAL));
    let got = c.send(GET, &mut refused, |b| remote.send(b), || panic!("asked again"));
    assert_eq!(got, Err(TransportError::Status(401)));
    assert_eq!(remote.seen(), vec![GET.to_vec(), GET.to_vec()]);
}

#[test]
fn a_credential_the_remote_refuses_is_dropped_and_never_sent_again() {
    let remote = Remote::new(vec![Ok(Err(401)), Ok(Err(401)), Ok(Err(401))]);
    let mut c = Credential::new();
    let mut refused = None;
    let got = c.send(GET, &mut refused, |b| remote.send(b), header);
    assert_eq!(got, Err(TransportError::Status(401)));
    assert_eq!(refused, Some(REFUSED_CREDENTIAL));
    let got = c.send(GET, &mut refused, |b| remote.send(b), || panic!("asked again"));
    assert_eq!(got, Err(TransportError::Status(401)));
    assert_eq!(remote.seen(), vec![GET.to_vec(), AUTHED.to_vec(), GET.to_vec()]);
}

#[test]
fn no_other_status_is_retried_and_a_redirect_is_not_followed() {
    for status in [301u16, 302, 307, 308, 403, 404, 500] {
        let remote = Remote::new(vec![Ok(Err(status))]);
        let mut c = Credential::new();
        let mut refused = None;
        let got = c.send(GET, &mut refused, |b| remote.send(b), || panic!("asked on {status}"));
        assert_eq!(got, Err(TransportError::Status(status)));
        assert_eq!(remote.seen().len(), 1);
        assert_eq!(refused, None);
    }
    // Nor once a credential is held: a redirect answered to an
    // authorized request ends it, and the header goes nowhere else.
    let remote = Remote::new(vec![Ok(Err(401)), Ok(Err(302))]);
    let mut c = Credential::new();
    let mut refused = None;
    let got = c.send(GET, &mut refused, |b| remote.send(b), header);
    assert_eq!(got, Err(TransportError::Status(302)));
    assert_eq!(remote.seen().len(), 2);
}

#[test]
fn a_connection_that_fails_is_the_answer_whatever_the_credential() {
    let remote = Remote::new(vec![Err(TransportError::Closed)]);
    let mut c = Credential::new();
    let mut refused = None;
    let got = c.send(GET, &mut refused, |b| remote.send(b), || panic!("asked"));
    assert_eq!(got, Err(TransportError::Closed));
    let remote = Remote::new(vec![Ok(Err(401)), Err(TransportError::Unreachable)]);
    let got = Credential::new().send(GET, &mut refused, |b| remote.send(b), header);
    assert_eq!(got, Err(TransportError::Unreachable));
}

#[test]
fn a_request_that_already_names_authorization_is_not_sent_with_another() {
    let named = b"GET / HTTP/1.1\r\nAuthorization: Bearer x\r\nHost: h\r\n\r\n";
    let remote = Remote::new(vec![Ok(Err(401))]);
    let mut refused = None;
    let got = Credential::new().send(named, &mut refused, |b| remote.send(b), header);
    assert_eq!(got, Err(TransportError::Malformed));
    assert_eq!(remote.seen().len(), 1);
}

#[test]
fn the_person_is_told_where_to_act_and_nothing_else() {
    for line in [WANTS_CREDENTIAL, REFUSED_CREDENTIAL] {
        assert!(line.contains("Credentials panel"), "{line}");
        assert!(line.is_ascii() && !line.contains('\n'));
    }
}

/// Every `.rs` file under the terminal's sources, with its path from there.
fn terminal_sources() -> Vec<(String, String)> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../capsule_terminal/src");
    let mut out = Vec::new();
    let mut dirs = vec![root.clone()];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let name = path.strip_prefix(&root).unwrap().to_string_lossy().into_owned();
                out.push((name, std::fs::read_to_string(&path).unwrap()));
            }
        }
    }
    assert!(out.len() > 100, "the terminal's sources were not found");
    out
}

#[test]
fn the_https_scheme_the_keyring_is_told_is_only_ever_the_tls_transport_s() {
    // credential.rs tells the keyring the scheme is https. That is true
    // only while the one way a credential is asked for, and the one way it
    // is sent, is the TLS transport on 443: a later plain-HTTP transport
    // reusing credential.rs must fail here, not inherit the claim.
    let sources = terminal_sources();
    let callers = |needle: &str| -> Vec<String> {
        sources.iter().filter(|(_, text)| text.contains(needle)).map(|(n, _)| n.clone()).collect()
    };
    assert_eq!(callers("release_request("), ["git/transport/credential.rs"]);
    let credential = &sources.iter().find(|(n, _)| n == "git/transport/credential.rs").unwrap().1;
    assert!(credential.contains("release_request(SEQ, mk_getpid(), b\"https\""));
    assert_eq!(callers("credential::authorization("), ["git/transport/round_trip.rs"]);
    // round_trip is the Https transport's only way out, and its only
    // connection is TLS to the remote's host on 443, verified before any
    // request is sealed (nonos_tls::exchange).
    let mut users = callers("round_trip(");
    users.sort();
    assert_eq!(users, ["git/transport/https_transport.rs", "git/transport/round_trip.rs"]);
    let round_trip = &sources.iter().find(|(n, _)| n == "git/transport/round_trip.rs").unwrap().1;
    assert_eq!(round_trip.matches("connect(").count(), 1);
    assert!(round_trip.contains("RouteStream::connect(https.route, &https.remote.host, 443)"));
    assert!(round_trip.contains("exchange(&mut io, &https.remote.host, request,"));
    assert!(round_trip.contains("use nonos_tls::exchange;"));
    // The module stays private to the transport.
    let transport = &sources.iter().find(|(n, _)| n == "git/transport/mod.rs").unwrap().1;
    assert!(transport.contains("\nmod credential;\n") && !transport.contains("pub mod credential"));
}
