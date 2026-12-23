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

//! The mark that settings were saved once, against a scripted TPM. What a
//! real one makes of the commands is held by the swtpm test of
//! tpm_enroll_proofs.

use crate::security::tpm_nv::settings_mark::*;

const WRITTEN: u32 = 1 << 29;

/// A TPM with one index, or none, that defines and writes on request.
struct Tpm {
    at: Option<u32>,
    alg: u16,
    index: u32,
    owner_sealed: bool,
    /// Answers a write with an error.
    worn: bool,
    silent: bool,
    got: Vec<u32>,
}

fn tpm(at: Option<u32>) -> Tpm {
    Tpm { at, alg: 0x0B, index: MARK, owner_sealed: false, worn: false, silent: false, got: vec![] }
}

impl Tpm {
    fn run(&mut self, cmd: &[u8], resp: &mut [u8]) -> Option<usize> {
        if self.silent {
            return None;
        }
        assert_eq!(u32::from_be_bytes(cmd[2..6].try_into().unwrap()) as usize, cmd.len());
        let cc = u32::from_be_bytes(cmd[6..10].try_into().unwrap());
        self.got.push(cc);
        let (rc, body) = match cc {
            0x169 => match self.at {
                None => (0x18B, vec![]),
                Some(a) => {
                    let index = self.index.to_be_bytes();
                    let public = [&index[..], &self.alg.to_be_bytes(), &a.to_be_bytes()];
                    (0, [&[0, 14][..], &public.concat(), &[0, 0, 0, 1, 0, 0]].concat())
                }
            },
            0x12A if self.owner_sealed => (0x9A2, vec![]),
            0x12A => {
                let tail = &cmd[cmd.len() - 14..];
                assert_eq!(tail[..4], MARK.to_be_bytes());
                assert_eq!(tail[12..], [0, 1], "one byte");
                self.at = Some(u32::from_be_bytes(tail[6..10].try_into().unwrap()));
                (0, vec![])
            }
            0x137 if self.worn => (0x923, vec![]),
            0x137 => {
                self.at = self.at.map(|a| a | WRITTEN);
                (0, vec![])
            }
            _ => panic!("{cc:#x}"),
        };
        let len = 10 + body.len();
        resp[..2].copy_from_slice(&[0x80, if body.is_empty() { 2 } else { 1 }]);
        resp[2..6].copy_from_slice(&(len as u32).to_be_bytes());
        resp[6..10].copy_from_slice(&u32::to_be_bytes(rc));
        resp[10..len].copy_from_slice(&body);
        Some(len)
    }
}

fn state(t: &mut Tpm) -> Mark {
    mark_state(&mut |c: &[u8], r: &mut [u8]| t.run(c, r))
}

#[test]
fn a_save_sets_the_mark_once_and_a_boot_alone_does_not() {
    let mut t = tpm(None);
    assert_eq!(state(&mut t), Mark::Absent);
    let ready = prepare(&mut |c: &[u8], r: &mut [u8]| t.run(c, r));
    assert_eq!((ready, state(&mut t)), (Mark::Ready, Mark::Ready), "defined, not set");
    assert!(set(&mut |c: &[u8], r: &mut [u8]| t.run(c, r)));
    assert_eq!(state(&mut t), Mark::Set);
    let writes = |t: &Tpm| t.got.iter().filter(|c| **c == 0x137).count();
    assert!(set(&mut |c: &[u8], r: &mut [u8]| t.run(c, r)));
    assert_eq!(writes(&t), 1, "the NV of a TPM wears");
}

#[test]
fn a_tpm_that_keeps_no_mark_never_says_it_does() {
    let sealed = Tpm { owner_sealed: true, ..tpm(None) };
    let silent = Tpm { silent: true, ..tpm(None) };
    for (mut t, stands) in [(sealed, Mark::Absent), (silent, Mark::Unknown)] {
        assert_eq!(prepare(&mut |c: &[u8], r: &mut [u8]| t.run(c, r)), stands);
        assert!(!set(&mut |c: &[u8], r: &mut [u8]| t.run(c, r)));
        assert!(!t.got.contains(&0x137));
    }
    let mut worn = Tpm { worn: true, ..tpm(None) };
    assert!(!set(&mut |c: &[u8], r: &mut [u8]| worn.run(c, r)), "an answer is no mark");
    assert_eq!(state(&mut worn), Mark::Ready);
}

/// An index with other rules, another hash or another number is not ours.
#[test]
fn an_index_of_someone_else_is_no_mark() {
    let mut t = tpm(None);
    prepare(&mut |c: &[u8], r: &mut [u8]| t.run(c, r));
    let ours = t.at.expect("defined");
    for bit in (0..32).filter(|b| 1u32 << b != WRITTEN) {
        assert_eq!(state(&mut tpm(Some((ours | WRITTEN) ^ 1 << bit))), Mark::Unknown, "{bit}");
    }
    let odd = [Tpm { alg: 0x0C, ..tpm(Some(ours)) }, Tpm { index: MARK + 1, ..tpm(Some(ours)) }];
    for mut t in odd {
        assert_eq!(state(&mut t), Mark::Unknown);
    }
}
