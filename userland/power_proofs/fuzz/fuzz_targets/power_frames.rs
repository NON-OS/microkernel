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

//! Any bytes as a request to capsule_power, on its `power` port or as a
//! `power.off` frame, and as the answer the shell reads back. Nothing
//! panics. A request read keeps the header it was sent with and the
//! payload its length names; a reply written reads back as one. Only
//! the shell's own frame is a well formed power-off, and only it from
//! the shell powers off. A refusal echoes the header, and the shell hears
//! it as refused only when it answers the request it sent.

#![no_main]

use libfuzzer_sys::fuzz_target;
use power_proofs::frame::{heard, request, Heard};
use power_proofs::protocol::{parse, response_header, write_status, HDR_LEN, MAGIC, VERSION};
use power_proofs::protocol::{E_BAD_LEN, E_BAD_MAGIC, E_BAD_VERSION, STATUS_LEN};
use power_proofs::rule::{op_allowed, verdict, Caller, Verdict, INSTALLERS};
use power_proofs::who::{classify, SHELL};
use power_proofs::wire::{is_poff, refusal, well_formed};

fn word(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}

/// Whether `b` is the very frame the shell sends, for its request id.
fn shells(b: &[u8]) -> bool {
    b.len() == HDR_LEN && b == request(word(b, 12))
}

fuzz_target!(|data: &[u8]| {
    let Some((&[how, s0, s1, s2], rest)) = data.split_first_chunk::<4>() else { return };
    let mut buf = rest.to_vec();
    if how & 0x40 != 0 {
        buf.resize(HDR_LEN, 0);
    }
    if how & 1 != 0 && buf.len() >= 6 {
        buf[..4].copy_from_slice(&MAGIC.to_le_bytes());
        buf[4..6].copy_from_slice(&VERSION.to_le_bytes());
    } else if how & 0x20 != 0 && buf.len() >= 8 {
        buf[..8].copy_from_slice(&request(0)[..8]);
    }
    match parse(&buf) {
        Ok((req, payload)) => {
            assert_eq!((word(&buf, 0), &buf[4..6]), (MAGIC, &VERSION.to_le_bytes()[..]));
            assert_eq!(
                (req.op.to_le_bytes(), req.flags.to_le_bytes()),
                ([buf[6], buf[7]], [buf[8], buf[9]])
            );
            assert_eq!(req.request_id, word(&buf, 12));
            assert_eq!(payload, &buf[HDR_LEN..HDR_LEN + word(&buf, 16) as usize]);
            let status = i32::from_le_bytes([s0, s1, s2, how]);
            let mut out = [0xa5u8; HDR_LEN + STATUS_LEN];
            response_header(&mut out, &req, STATUS_LEN as u32);
            write_status(&mut out, status);
            let (back, said) = parse(&out).ok().expect("a reply reads back");
            assert_eq!((back.op, back.flags, back.request_id), (req.op, req.flags, req.request_id));
            assert_eq!((&out[10..12], said), (&[0u8, 0][..], &status.to_le_bytes()[..]));
        }
        Err((req, e)) => {
            assert!([E_BAD_LEN, E_BAD_MAGIC, E_BAD_VERSION].contains(&e), "status {e}");
            if buf.len() < HDR_LEN {
                assert_eq!((e, req.op, req.flags, req.request_id), (E_BAD_LEN, 0, 0, 0));
            }
        }
    }

    let id = word(&[s0, s1, s2, how], 0);
    let sent = request(id);
    assert!(well_formed(&sent) && is_poff(&sent));
    if well_formed(&buf) {
        assert!(shells(&buf), "only the shell's frame is well formed");
    }
    let shell = how & 2 != 0;
    let off = verdict(well_formed(&buf), shell) == Verdict::Off;
    assert_eq!(off, shell && shells(&buf));
    let status = -i32::from(s0 % 100) - 1;
    let r = refusal(&buf, status);
    let n = buf.len().min(HDR_LEN);
    assert_eq!(
        (&r[..n], &r[n..HDR_LEN], &r[HDR_LEN..]),
        (&buf[..n], &[0u8; HDR_LEN][..HDR_LEN - n], &status.to_le_bytes()[..])
    );
    let answer = heard(r.len() as i64, &r, id);
    let mut padded = [0u8; HDR_LEN];
    padded[..n].copy_from_slice(&buf[..n]);
    let ours = is_poff(&buf) && word(&padded, 12) == id;
    assert_eq!(answer, if ours { Heard::Refused(status) } else { Heard::Garbled });
    assert_eq!(heard(24, &refusal(&sent, status), id), Heard::Refused(status));
    let rc = i64::from(s1) - 8;
    match heard(rc, rest, id) {
        Heard::Silent => assert!(rc < 0),
        Heard::Refused(st) => {
            assert!(rc >= 24 && rest.len() >= 24 && st == word(rest, HDR_LEN) as i32)
        }
        Heard::Garbled => {}
    }

    let names = [SHELL, INSTALLERS[0], INSTALLERS[1]];
    let who =
        classify(|s| names.iter().enumerate().any(|(i, n)| how >> (2 + i) & 1 == 1 && *n == s));
    let expect = match (how >> 2 & 1, how >> 3 & 3) {
        (1, _) => Caller::Shell,
        (0, 0) => Caller::Other,
        _ => Caller::Installer,
    };
    assert_eq!(who, expect);
    let (op, may) = (u16::from(s2 % 5), op_allowed(u16::from(s2 % 5), who));
    assert!(may || op == 2 || op == 3);
    assert!(!(op == 3 && may) || who == Caller::Shell, "a shutdown not from the shell");
    assert!(!(op == 2 && may) || who != Caller::Other, "a reboot from anyone");
});
