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

use crate::security::tpm_nv::settings_lock::{close, Lock};
use crate::security::tpm_nv::settings_mac::{settings_mac, SELECTION};

const SESSION: u32 = 0x0300_0001;
const KEY: u32 = 0x8000_0001;

/// A TPM that answers each command code from a list, and keeps what it got.
struct Script {
    got: Vec<(u32, Vec<u8>)>,
    owner_sealed: bool,
    fail: Option<usize>,
    pcr12: Option<[u8; 32]>,
    /// Whether the TPM does what an extend asks.
    extends: bool,
    /// How many reads of PCR 12 go unanswered first.
    mute: usize,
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
            0x17E if self.mute > 0 => {
                self.mute -= 1;
                return None;
            }
            0x17E => match self.pcr12 {
                Some(v) => {
                    let head = [&[0, 0, 0, 9][..], &cmd[10..20], &[0, 0, 0, 1, 0, 32]].concat();
                    answer(0, &[&head[..], &v].concat())
                }
                None => answer(0, &[0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, 0]),
            },
            0x182 => {
                assert_eq!(cmd[10..14], 12u32.to_be_bytes());
                if self.extends {
                    self.pcr12 = Some(cmd[cmd.len() - 32..].try_into().unwrap());
                }
                answer(0, &[])
            }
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
    let mut s =
        Script { got: vec![], owner_sealed, fail, pcr12: Some([0; 32]), extends: true, mute: 0 };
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
    assert_eq!(codes(&s), [0x17E, 0x176, 0x17F, 0x189, 0x131, 0x155, 0x165, 0x165]);
    assert_eq!(&s.got[2].1[16..], &SELECTION);
    assert_eq!(SELECTION[7..], [1 << 7, 1 << (12 - 8), 0]);
    let create = &s.got[4].1;
    assert!(create.windows(32).any(|w| w == [0x5A; 32]), "the policy of the session");
    let hmac = &s.got[5].1;
    assert_eq!(hmac[10..14], KEY.to_be_bytes());
    assert_eq!(hmac[18..22], SESSION.to_be_bytes(), "used through the policy, not a password");
    assert_eq!(&hmac[27..], [&[0u8, 8][..], b"settings", &[0, 0x0B]].concat());
}

#[test]
fn no_password_opens_the_key() {
    let (_, s) = seal(false, None);
    let c = &s.got[4].1;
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
    let want = [0x17E, 0x176, 0x17F, 0x189, 0x131, 0x176, 0x16C, 0x131, 0x155, 0x165, 0x165];
    assert_eq!(codes(&s), want);
    assert_eq!(s.got[6].1[14..18], 0x131u32.to_be_bytes(), "CreatePrimary alone");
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

fn at(pcr12: Option<[u8; 32]>, extends: bool) -> Script {
    Script { got: vec![], owner_sealed: false, fail: None, pcr12, extends, mute: 0 }
}

#[test]
fn there_is_no_seal_once_pcr_12_moved_or_where_there_is_none() {
    for pcr12 in [None, Some([1; 32])] {
        let mut s = at(pcr12, true);
        assert_eq!(settings_mac(&mut |c: &[u8], r: &mut [u8]| s.run(c, r), b"settings"), None);
        assert_eq!(codes(&s), [0x17E], "no key is even made");
    }
}

#[test]
fn the_lock_is_closed_by_the_firmware_or_by_the_command_and_read_back() {
    let shut = |mut s: Script| {
        let lock = close(&mut |c: &[u8], r: &mut [u8]| s.run(c, r), &[7; 32]);
        (lock, codes(&s), s.pcr12)
    };
    let extended = shut(at(Some([1; 32]), true));
    assert_eq!(extended, (Lock::Closed, vec![0x17E], Some([1; 32])), "extended once");
    let passed_by = shut(at(Some([0; 32]), true));
    assert_eq!(passed_by, (Lock::Closed, vec![0x17E, 0x182, 0x17E], Some([7; 32])));
    assert_eq!(shut(at(Some([0; 32]), false)).0, Lock::Open, "a TPM that only says it did");
    assert_eq!(shut(at(None, false)).0, Lock::Unknown);

    /* One answer lost is asked for again; none at all extends nothing. */
    let late = shut(Script { mute: 1, ..at(Some([1; 32]), true) });
    assert_eq!(late, (Lock::Closed, vec![0x17E, 0x17E], Some([1; 32])));
    let lost = shut(Script { mute: 9, ..at(Some([1; 32]), true) });
    assert_eq!(lost, (Lock::Unknown, vec![0x17E, 0x17E], Some([1; 32])));
    let open = shut(Script { mute: 1, ..at(Some([0; 32]), true) });
    assert_eq!((open.0, open.2), (Lock::Closed, Some([7; 32])));
}

#[test]
fn a_lock_left_open_gives_the_saved_record_up() {
    let measure = include_str!("../../../src/setup/measure.rs");
    let after = measure.find("extend_pcr_measurement(st,").expect("the firmware first");
    let close = measure.find("match close_settings(").expect("then the lock");
    let open = measure.find("Lock::Open => {").expect("its last answer");
    let given_up = measure.find("super::store::give_up(").expect("what follows");
    assert!(after < close && close < open && open < given_up);
    let store = include_str!("../../../src/setup/store.rs");
    let body = &store[store.find("fn give_up(").expect("give_up")..];
    assert!(body.contains(".delete()") && body.contains("count_save(bs)"));
}

/// The menu calls Hardened ready only where the floor check will pass: a
/// kept floor, or one an approval of this boot path lets the loader begin.
#[test]
fn a_floor_comes_only_when_kept_or_approved() {
    use crate::security::tpm_nv::pair_state::PairState;
    for (state, bare, covered) in [
        (PairState::Kept(0), true, true),
        (PairState::NotStarted, false, true),
        (PairState::BaseDeleted, false, false),
        (PairState::Unreadable, false, false),
    ] {
        assert_eq!((state.comes(false), state.comes(true)), (bare, covered), "{state:?}");
    }
}
