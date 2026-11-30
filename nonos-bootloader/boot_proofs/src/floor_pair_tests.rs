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

//! The protected floor pair's commands and checks (NKA-2026-006), without a
//! TPM: the definitions byte by byte, the name check's verdicts, the
//! approvals file, and the policy digests. The pair on a real TPM is held by
//! tpm_enroll_proofs' swtpm tests.

use sha2::{Digest, Sha256};

use crate::security::tpm_nv::approvals::{Approvals, DEV_MAGIC, ENTRIES_MAX, ENTRY_LEN, MAGIC};
use crate::security::tpm_nv::pcr4::{parse_pcr4, pcr_read};
use crate::security::tpm_nv::name_check::{classify, Found};
use crate::security::tpm_nv::pair::{
    base_public, counter_public, define, BASE, BASE_ATTRIBUTES, COUNTER, COUNTER_ATTRIBUTES, WRITELOCKED,
    WRITTEN,
};
use crate::security::tpm_nv::policy_digest::{
    a_hash, approved, auth_policy, name_of, p256_name, FLOOR_REF, PCR_SELECTION, TPM_CC_NV_INCREMENT,
};
use crate::security::tpm_nv::wire::{auth_area, frame, TPM_RS_PW};

fn sha(parts: &[&[u8]]) -> [u8; 32] {
    let mut h = Sha256::new();
    for p in parts {
        h.update(p);
    }
    h.finalize().into()
}

const POLICY: [u8; 32] = [0x5A; 32];

#[test]
fn the_pair_is_0x01000022_and_0x01000023_with_the_spec_attributes() {
    assert_eq!((COUNTER, BASE), (0x0100_0022, 0x0100_0023));
    // COUNTER | POLICYWRITE | AUTHREAD | NO_DA, and ORDINARY | POLICYWRITE |
    // AUTHREAD | WRITEDEFINE | NO_DA: neither PLATFORMCREATE nor POLICY_DELETE.
    assert_eq!(COUNTER_ATTRIBUTES, 0x0204_0018);
    assert_eq!(BASE_ATTRIBUTES, 0x0204_2008);
    for a in [COUNTER_ATTRIBUTES, BASE_ATTRIBUTES] {
        assert_eq!(a & (1 << 2), 0, "no AUTHWRITE: the authValue opens no write");
        assert_eq!(a & (1 << 10 | 1 << 30), 0, "no POLICY_DELETE, no PLATFORMCREATE");
    }
}

#[test]
fn the_definition_is_owner_authorized_with_the_policy_and_eight_bytes() {
    let public = counter_public(&POLICY);
    assert_eq!(public.len(), 4 + 2 + 4 + 2 + 32 + 2);
    assert_eq!(&public[..4], &COUNTER.to_be_bytes());
    assert_eq!(&public[4..6], &[0x00, 0x0B], "SHA-256 names it");
    assert_eq!(&public[6..10], &COUNTER_ATTRIBUTES.to_be_bytes());
    assert_eq!(&public[10..12], &[0, 32]);
    assert_eq!(&public[12..44], &POLICY);
    assert_eq!(&public[44..46], &[0, 8]);
    let cmd = define(&public);
    assert_eq!(u32::from_be_bytes(cmd[2..6].try_into().unwrap()) as usize, cmd.len());
    assert_eq!(&cmd[6..10], &0x12Au32.to_be_bytes(), "NV_DefineSpace");
    assert_eq!(&cmd[10..14], &0x4000_0001u32.to_be_bytes(), "under TPM_RH_OWNER");
    assert_eq!(&cmd[14..18], &9u32.to_be_bytes());
    assert_eq!(&cmd[18..22], &TPM_RS_PW.to_be_bytes());
    assert_eq!(&cmd[27..29], &[0, 0], "an empty index authValue");
    assert_eq!(&cmd[29..31], &(public.len() as u16).to_be_bytes());
    assert_eq!(&cmd[31..], &public[..]);
}

#[test]
fn a_frame_states_its_own_length_and_an_auth_area_is_nine_bytes() {
    let cmd = frame(0x8001, 0x176, &[1, 2, 3]);
    assert_eq!(cmd, [0x80, 0x01, 0, 0, 0, 13, 0, 0, 0x01, 0x76, 1, 2, 3]);
    let mut a = Vec::new();
    auth_area(&mut a, 0x0300_0000);
    assert_eq!(a, [0, 0, 0, 9, 3, 0, 0, 0, 0, 0, 0, 0, 0]);
}

fn found(public: &[u8], expected: &[u8]) -> Found {
    classify(public, &name_of(public), expected)
}

fn with_attrs(public: &[u8], attrs: u32) -> Vec<u8> {
    let mut p = public.to_vec();
    p[6..10].copy_from_slice(&attrs.to_be_bytes());
    p
}

#[test]
fn the_loaders_own_index_is_adopted_written_or_not() {
    let mine = counter_public(&POLICY);
    assert_eq!(found(&mine, &mine), Found::Ours { written: false });
    let written = with_attrs(&mine, COUNTER_ATTRIBUTES | WRITTEN);
    assert_eq!(found(&written, &mine), Found::Ours { written: true });
    let base = base_public(&POLICY);
    let locked = with_attrs(&base, BASE_ATTRIBUTES | WRITTEN | WRITELOCKED);
    assert_eq!(found(&locked, &base), Found::Ours { written: true }, "the state bits are masked");
}

#[test]
fn a_squatted_index_of_another_name_is_refused() {
    let mine = counter_public(&POLICY);
    // Other attributes: AUTHWRITE added, which would open writes to its authValue.
    assert_eq!(found(&with_attrs(&mine, COUNTER_ATTRIBUTES | 1 << 2), &mine), Found::Foreign);
    // Another authPolicy.
    assert_eq!(found(&counter_public(&[0x11; 32]), &mine), Found::Foreign);
    // Another size.
    let mut big = mine.clone();
    big[44..46].copy_from_slice(&16u16.to_be_bytes());
    assert_eq!(found(&big, &mine), Found::Foreign);
    // The base's definition at the counter's place.
    assert_eq!(found(&base_public(&POLICY), &mine), Found::Foreign);
    // A name that is not the hash of the public area answered.
    assert_eq!(classify(&mine, &[0; 34], &mine), Found::Foreign);
}

fn entry(cc: u32, approved: [u8; 32], fill: u8) -> Vec<u8> {
    let mut e = cc.to_be_bytes().to_vec();
    e.extend_from_slice(&approved);
    e.extend_from_slice(&[fill; 64]);
    e
}

#[test]
fn the_approvals_file_is_read_whole_or_not_at_all() {
    let mut file = MAGIC.to_vec();
    file.extend(entry(0x134, [1; 32], 7));
    file.extend(entry(0x137, [2; 32], 8));
    let a = Approvals::parse(&file).expect("two entries");
    let inc = a.find(0x134, &[1; 32]).expect("the increment's");
    assert_eq!((inc.r, inc.s), ([7; 32], [7; 32]));
    assert!(a.find(0x134, &[2; 32]).is_none(), "another PCR 4 is not approved");
    assert!(a.find(0x138, &[2; 32]).is_none(), "another command is not approved");
    assert!(Approvals::parse(&file[..file.len() - 1]).is_none(), "a partial entry");
    assert!(Approvals::parse(&file[1..]).is_none(), "another magic");
    let mut full = MAGIC.to_vec();
    for i in 0..=ENTRIES_MAX {
        full.extend(entry(0x134, [i as u8; 32], 0));
    }
    assert_eq!(full.len(), 8 + (ENTRIES_MAX + 1) * ENTRY_LEN);
    assert!(Approvals::parse(&full).is_none(), "more entries than are read");
}

#[test]
fn the_auth_policy_is_policy_authorize_by_the_key_under_the_floor_ref() {
    let (x, y) = ([3u8; 32], [4u8; 32]);
    let name = p256_name(&x, &y);
    assert_eq!(&name[..2], &[0x00, 0x0B]);
    let first = sha(&[&[0u8; 32], &0x16Au32.to_be_bytes(), &name]);
    assert_eq!(auth_policy(&name), sha(&[&first, FLOOR_REF]));
    assert_ne!(auth_policy(&name), auth_policy(&p256_name(&y, &x)), "another key, another policy");
    assert_eq!(a_hash(&[9; 32]), sha(&[&[9u8; 32], FLOOR_REF]));
    assert_ne!(FLOOR_REF, b"NONOS-DEVICE-SECRET-v1", "never the device secret's ref");
}

/// A file a development scratch key signed reads like a release's and says
/// so; the loader logs it ("floor approvals: dev scratch key").
#[test]
fn a_dev_approvals_file_is_read_and_marked() {
    let mut release = MAGIC.to_vec();
    release.extend(entry(0x134, [1; 32], 7));
    let mut dev = DEV_MAGIC.to_vec();
    dev.extend(entry(0x134, [1; 32], 7));
    let (r, d) = (Approvals::parse(&release).expect("release"), Approvals::parse(&dev).expect("dev"));
    assert!(!r.dev() && d.dev());
    assert_eq!(d.find(0x134, &[1; 32]), r.find(0x134, &[1; 32]), "the same entries");
    assert!(!Approvals::NONE.dev());
}

/// PCR_Read of PCR 4: the selection the loader asks for, and an answer read
/// only when the TPM read back that selection and one 32-byte digest.
#[test]
fn pcr_read_asks_for_pcr_4_and_reads_only_its_answer() {
    let cmd = pcr_read();
    assert_eq!(&cmd[..10], &[0x80, 0x01, 0, 0, 0, 20, 0, 0, 0x01, 0x7E]);
    assert_eq!(&cmd[10..], &PCR_SELECTION);
    let mut resp = vec![0x80, 0x01, 0, 0, 0, 62, 0, 0, 0, 0];
    resp.extend_from_slice(&5u32.to_be_bytes());
    resp.extend_from_slice(&PCR_SELECTION);
    resp.extend_from_slice(&1u32.to_be_bytes());
    resp.extend_from_slice(&[0, 32]);
    resp.extend_from_slice(&[0xAB; 32]);
    assert_eq!(parse_pcr4(&resp, resp.len()), Some([0xAB; 32]));
    let mut other = resp.clone();
    other[21] = 0x01;
    assert_eq!(parse_pcr4(&other, other.len()), None, "another PCR read back");
    let mut none = resp.clone();
    none[27] = 0;
    assert_eq!(parse_pcr4(&none, none.len()), None, "no digest");
    assert_eq!(parse_pcr4(&resp, 40), None, "a short answer");
}

/// The loader's approved policy is the release tool's (tools/nonos_policy/
/// floor.py, approved), and `cover` finds an approval only at the PCR 4 it
/// was made for.
#[test]
fn the_loader_knows_which_pcr_4_its_approvals_cover() {
    let pcr4: [u8; 32] = core::array::from_fn(|i| i as u8);
    let want = "9752ad672506807bbde43c8d285b50880a056999274d976c90b30ea2ca8dc265";
    let got: String = approved(TPM_CC_NV_INCREMENT, &pcr4).iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(got, want, "the release tool's digest for NV_Increment at this PCR 4");
    let mut file = MAGIC.to_vec();
    file.extend(entry(TPM_CC_NV_INCREMENT, approved(TPM_CC_NV_INCREMENT, &pcr4), 1));
    let a = Approvals::parse(&file).expect("one entry");
    assert!(a.cover(&pcr4));
    assert!(!a.cover(&[0xEE; 32]), "another boot path");
    assert!(!Approvals::NONE.cover(&pcr4));
}
