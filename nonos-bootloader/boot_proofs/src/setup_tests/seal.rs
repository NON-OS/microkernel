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

//! The seal: the commands a TPM gets, in order, and that whatever it answers
//! every session and key is given back. What a real TPM makes of them is
//! held by the swtpm test of tpm_enroll_proofs.

use crate::security::tpm_nv::settings_mac::{settings_mac, SELECTION};

const SESSION: u32 = 0x0300_0001;
const KEY: u32 = 0x8000_0001;

/// A TPM that answers each command code from a list, and keeps what it got.
struct Script {
    got: Vec<(u32, Vec<u8>)>,
    owner_sealed: bool,
    fail: Option<usize>,
}

fn answer(rc: u32, body: &[u8]) -> Vec<u8> {
    let mut r = vec![0x80, 0x02];
    r.extend_from_slice(&(10 + body.len() as u32).to_be_bytes());
    r.extend_from_slice(&rc.to_be_bytes());
    r.extend_from_slice(body);
    r
}

impl Script {
    fn run(&mut self, cmd: &[u8], resp: &mut [u8]) -> Option<usize> {
        let cc = u32::from_be_bytes(cmd[6..10].try_into().unwrap());
        assert_eq!(u32::from_be_bytes(cmd[2..6].try_into().unwrap()) as usize, cmd.len());
        let password = cc == 0x131 && cmd[18..22] == 0x4000_0009u32.to_be_bytes();
        self.got.push((cc, cmd.to_vec()));
        let digest = |v: u8| [vec![0, 32], vec![v; 32]].concat();
        let r = match cc {
            _ if self.fail == Some(self.got.len() - 1) => answer(0x101, &[]),
            0x131 if password && self.owner_sealed => answer(0x9A2, &[]),
            0x176 => answer(0, &SESSION.to_be_bytes()),
            0x189 => answer(0, &digest(0x5A)),
            0x131 => answer(0, &KEY.to_be_bytes()),
            0x155 => answer(0, &[vec![0, 0, 0, 34], digest(0xAB)].concat()),
            _ => answer(0, &[]),
        };
        resp[..r.len()].copy_from_slice(&r);
        Some(r.len())
    }
}

fn seal(owner_sealed: bool, fail: Option<usize>) -> (Option<[u8; 32]>, Script) {
    let mut s = Script { got: vec![], owner_sealed, fail };
    let mac = settings_mac(&mut |c: &[u8], r: &mut [u8]| s.run(c, r), b"settings");
    (mac, s)
}

fn codes(s: &Script) -> Vec<u32> {
    s.got.iter().map(|g| g.0).collect()
}

#[test]
fn the_key_is_bound_to_pcr_7_and_12_before_it_is_used() {
    let (mac, s) = seal(false, None);
    assert_eq!(mac, Some([0xAB; 32]));
    assert_eq!(codes(&s), [0x176, 0x17F, 0x189, 0x131, 0x155, 0x165, 0x165]);
    assert_eq!(&s.got[1].1[16..], &SELECTION);
    assert_eq!(SELECTION[7..], [1 << 7, 1 << (12 - 8), 0]);
    let create = &s.got[3].1;
    assert!(create.windows(32).any(|w| w == [0x5A; 32]), "the policy of the session");
    let hmac = &s.got[4].1;
    assert_eq!(hmac[10..14], KEY.to_be_bytes());
    assert_eq!(hmac[18..22], SESSION.to_be_bytes(), "used through the policy, not a password");
    assert_eq!(&hmac[27..], [&[0u8, 8][..], b"settings", &[0, 0x0B]].concat());
}

#[test]
fn no_password_opens_the_key() {
    let (_, s) = seal(false, None);
    let c = &s.got[3].1;
    let at = c.windows(6).position(|w| w == [0, 0x08, 0, 0x0B, 0, 4]).expect("KEYEDHASH, SHA-256");
    let attributes = u32::from_be_bytes(c[at + 4..at + 8].try_into().unwrap());
    assert_eq!(attributes & (1 << 6), 0, "userWithAuth");
    assert_ne!(attributes & (1 << 1), 0, "fixedTPM");
    assert_eq!(attributes, 0x0004_0032);
}

#[test]
fn a_sealed_owner_allows_the_key_by_its_policy() {
    let (mac, s) = seal(true, None);
    assert!(mac.is_some());
    let want = [0x176, 0x17F, 0x189, 0x131, 0x176, 0x16C, 0x131, 0x155, 0x165, 0x165];
    assert_eq!(codes(&s), want);
    assert_eq!(s.got[5].1[14..18], 0x131u32.to_be_bytes(), "CreatePrimary alone");
}

#[test]
fn whatever_fails_there_is_no_seal_and_nothing_is_left_open() {
    for owner in [false, true] {
        let steps = seal(owner, None).1.got.len();
        for fail in 0..steps {
            let (mac, s) = seal(owner, Some(fail));
            let hmac = s.got.iter().position(|g| g.0 == 0x155);
            assert_eq!(mac.is_some(), hmac.is_some_and(|h| h != fail), "step {fail}");
            let opened = s.got.iter().enumerate();
            let sessions = opened.clone().filter(|(i, g)| g.0 == 0x176 && *i != fail).count();
            let consumed = opened.filter(|(i, g)| {
                g.0 == 0x131 && *i != fail && g.1[18..22] == SESSION.to_be_bytes()
            });
            let flushed = s.got.iter().filter(|g| g.0 == 0x165);
            let flushed = flushed.filter(|g| g.1[10..14] == SESSION.to_be_bytes()).count();
            assert_eq!(flushed, sessions - consumed.count(), "step {fail}, sealed owner {owner}");
            let made = s.got.last().is_some() && hmac.is_some();
            let keys = s.got.iter().filter(|g| g.0 == 0x165 && g.1[10..14] == KEY.to_be_bytes());
            assert_eq!(keys.count(), made as usize, "step {fail}");
        }
    }
}
