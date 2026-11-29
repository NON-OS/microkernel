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
//! The fetch request and the capability list, byte for byte at their edges.

use nonos_git::{advertised_caps, encode_pkt, fetch_request, FetchAsk, ObjectId, DEEPEN_ALL};

fn id(n: u8) -> ObjectId {
    ObjectId::from_bytes([n; 20])
}

fn advert(first_line: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    encode_pkt(b"# service=git-upload-pack\n", &mut out);
    out.extend_from_slice(b"0000");
    encode_pkt(first_line, &mut out);
    out.extend_from_slice(b"0000");
    out
}

fn caps(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn capabilities_are_read_from_the_first_ref_only() {
    let mut line =
        format!("{} HEAD\0shallow ofs-delta agent=git/2.43.0\n", id(1).to_hex()).into_bytes();
    let mut body = advert(&line);
    assert_eq!(
        advertised_caps(&body).unwrap(),
        caps(&["shallow", "ofs-delta", "agent=git/2.43.0"])
    );
    // No NUL: no capabilities.
    line = format!("{} HEAD\n", id(1).to_hex()).into_bytes();
    body = advert(&line);
    assert!(advertised_caps(&body).unwrap().is_empty());
    // An empty repository's listing still carries them.
    let empty = format!("{} capabilities^{{}}\0shallow\n", ObjectId::from_bytes([0; 20]).to_hex());
    assert_eq!(advertised_caps(&advert(empty.as_bytes())).unwrap(), caps(&["shallow"]));
}

#[test]
fn a_capability_with_a_control_byte_is_refused_and_an_overlong_one_skipped() {
    let bad = format!("{} HEAD\0shallow ofs\x07delta\n", id(1).to_hex());
    assert!(advertised_caps(&advert(bad.as_bytes())).is_err());
    let long = format!("{} HEAD\0{} shallow\n", id(1).to_hex(), "x".repeat(129));
    assert_eq!(advertised_caps(&advert(long.as_bytes())).unwrap(), caps(&["shallow"]));
    let at_limit = "y".repeat(128);
    let ok = format!("{} HEAD\0{at_limit}\n", id(1).to_hex());
    assert_eq!(advertised_caps(&advert(ok.as_bytes())).unwrap(), caps(&[&at_limit]));
}

#[test]
fn an_advertisement_without_the_banner_is_refused() {
    let mut body = Vec::new();
    encode_pkt(format!("{} HEAD\0shallow\n", id(1).to_hex()).as_bytes(), &mut body);
    assert!(advertised_caps(&body).is_err());
    assert!(advertised_caps(b"").is_err());
    assert!(advertised_caps(b"00").is_err());
}

#[test]
fn the_request_is_byte_exact() {
    let ask = FetchAsk { wants: &[id(1)], haves: &[id(2)], shallow: &[id(3)], deepen: None };
    let body = fetch_request(&ask, &caps(&["shallow", "ofs-delta", "no-progress"])).unwrap();
    let mut want = Vec::new();
    encode_pkt(
        format!("want {} no-progress ofs-delta shallow\n", id(1).to_hex()).as_bytes(),
        &mut want,
    );
    encode_pkt(format!("shallow {}\n", id(3).to_hex()).as_bytes(), &mut want);
    want.extend_from_slice(b"0000");
    encode_pkt(format!("have {}\n", id(2).to_hex()).as_bytes(), &mut want);
    encode_pkt(b"done\n", &mut want);
    assert_eq!(body, want);
}

#[test]
fn only_advertised_capabilities_are_claimed() {
    let ask = FetchAsk { wants: &[id(1)], haves: &[], shallow: &[], deepen: None };
    let body = fetch_request(&ask, &[]).unwrap();
    let mut want = Vec::new();
    encode_pkt(format!("want {}\n", id(1).to_hex()).as_bytes(), &mut want);
    want.extend_from_slice(b"0000");
    encode_pkt(b"done\n", &mut want);
    assert_eq!(body, want);
}

#[test]
fn shallow_work_needs_the_capability_and_a_depth_above_zero() {
    let shallow = [id(3)];
    let ask = FetchAsk { wants: &[id(1)], haves: &[], shallow: &shallow, deepen: None };
    assert!(fetch_request(&ask, &caps(&["ofs-delta"])).is_none());
    let ask = FetchAsk { wants: &[id(1)], haves: &[], shallow: &[], deepen: Some(0) };
    assert!(fetch_request(&ask, &caps(&["shallow"])).is_none());
    let ask = FetchAsk { wants: &[], haves: &[], shallow: &[], deepen: None };
    assert!(fetch_request(&ask, &caps(&["shallow"])).is_none());
    let ask = FetchAsk { wants: &[id(1)], haves: &[], shallow: &[], deepen: Some(u32::MAX) };
    let body = fetch_request(&ask, &caps(&["shallow"])).unwrap();
    let text = String::from_utf8(body).unwrap();
    assert!(text.contains(&format!("deepen {DEEPEN_ALL}\n")), "{text}");
}

#[test]
fn haves_stop_at_the_bound() {
    let haves: Vec<ObjectId> = (0..300u16)
        .map(|i| {
            let mut b = [0u8; 20];
            b[..2].copy_from_slice(&i.to_be_bytes());
            ObjectId::from_bytes(b)
        })
        .collect();
    let ask = FetchAsk { wants: &[id(1)], haves: &haves, shallow: &[], deepen: None };
    let body = fetch_request(&ask, &[]).unwrap();
    let count = body.windows(5).filter(|w| w == b"have ").count();
    assert_eq!(count, nonos_git::MAX_HAVES);
}

mod reply {
    use super::id;
    use nonos_git::{encode_pkt, read_fetch_reply, TransportError};

    const PACK: &[u8] = b"PACK\0\0\0\x02\0\0\0\0";

    fn pkt(line: &str) -> Vec<u8> {
        let mut out = Vec::new();
        encode_pkt(line.as_bytes(), &mut out);
        out
    }

    #[test]
    fn nak_then_the_pack() {
        let mut body = pkt("NAK\n");
        body.extend_from_slice(PACK);
        let reply = read_fetch_reply(&body, false).unwrap();
        assert_eq!(reply.pack, PACK);
        assert!(reply.shallow.is_empty() && reply.unshallow.is_empty());
    }

    #[test]
    fn the_shallow_section_is_read_when_one_was_asked_for() {
        let mut body = pkt(&format!("shallow {}\n", id(4).to_hex()));
        body.extend(pkt(&format!("unshallow {}\n", id(5).to_hex())));
        body.extend_from_slice(b"0000");
        body.extend(pkt(&format!("ACK {}\n", id(6).to_hex())));
        body.extend_from_slice(PACK);
        let reply = read_fetch_reply(&body, true).unwrap();
        assert_eq!(reply.shallow, vec![id(4)]);
        assert_eq!(reply.unshallow, vec![id(5)]);
        // Read without expecting the section, the same bytes are refused.
        assert!(read_fetch_reply(&body, false).is_err());
    }

    #[test]
    fn an_err_line_is_the_server_refusing() {
        let body = pkt("ERR upload-pack: not our ref\n");
        assert_eq!(read_fetch_reply(&body, false).err(), Some(TransportError::Refused));
        assert_eq!(read_fetch_reply(&body, true).err(), Some(TransportError::Refused));
    }

    #[test]
    fn anything_else_is_refused() {
        // A second acknowledgement where the pack should be.
        let mut body = pkt("NAK\n");
        body.extend(pkt("NAK\n"));
        assert_eq!(read_fetch_reply(&body, false).err(), Some(TransportError::Malformed));
        // A short id, a bad hex digit, a flush instead of an ack, nothing at all.
        let short = pkt(&format!("ACK {}\n", &id(6).to_hex()[..39]));
        assert!(read_fetch_reply(&short, false).is_err());
        let bad = pkt(&format!("ACK {}g\n", &id(6).to_hex()[..39]));
        assert!(read_fetch_reply(&bad, false).is_err());
        assert!(read_fetch_reply(b"0000", false).is_err());
        assert!(read_fetch_reply(b"", false).is_err());
        assert!(read_fetch_reply(b"", true).is_err());
        // A shallow section with no flush runs out of bytes.
        let open = pkt(&format!("shallow {}\n", id(4).to_hex()));
        assert!(read_fetch_reply(&open, true).is_err());
        // NAK and then no pack.
        assert!(read_fetch_reply(&pkt("NAK\n"), false).is_err());
    }
}
