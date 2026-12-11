// NONOS Operating System (AGPL-3.0-or-later)
//! The seal of the receipt. The challenge is BLAKE3 over its domain and the
//! report, checked against a value computed apart from this code (the
//! the Python BLAKE3 of the tree, tools/nonos_linux_pack/blake3.py). The bundle reads
//! back what it wrote for every pair of part lengths up to 40, and every cut,
//! every header byte changed and every length field changed is refused.

use hwreport_seal::{challenge, read, write, Refused, Sealed};

const REPORT: &[u8] = b"NONOS-HWREPORT 1\nbuild c p\nposture confined\nend 3\n";

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn sealed(r: usize, q: usize) -> Vec<u8> {
    let report: Vec<u8> = (0..r).map(|i| i as u8).collect();
    let quote: Vec<u8> = (0..q).map(|i| (i * 7) as u8).collect();
    let mut out = vec![0u8; 28 + r + q];
    let n = write(&Sealed { report: &report, quote: &quote }, &mut out).expect("room");
    assert_eq!(n, out.len());
    out
}

#[test]
fn the_challenge_matches_an_independent_blake3() {
    assert_eq!(
        hex(&challenge(REPORT)),
        "e738161843a224bd84d125ebd80a08f37114a0fec0683e897d079103ed5e263d"
    );
}

#[test]
fn every_report_byte_changes_the_challenge() {
    let base = challenge(REPORT);
    for at in 0..REPORT.len() {
        let mut r = REPORT.to_vec();
        r[at] ^= 1;
        assert_ne!(challenge(&r), base, "byte {at}");
    }
}

#[test]
fn round_trip_every_length_pair() {
    for r in 0..=40 {
        for q in 0..=40 {
            let b = sealed(r, q);
            let s = read(&b).expect("reads back");
            assert_eq!((s.report.len(), s.quote.len()), (r, q));
            assert!(s.report.iter().enumerate().all(|(i, x)| *x == i as u8));
        }
    }
}

#[test]
fn every_cut_and_every_extra_byte_is_refused() {
    let b = sealed(17, 23);
    for n in 0..b.len() {
        assert!(read(&b[..n]).is_err(), "cut to {n}");
    }
    let mut longer = b.clone();
    longer.push(0);
    assert_eq!(read(&longer), Err(Refused::Trailing));
}

#[test]
fn every_header_byte_changed_is_refused() {
    let b = sealed(5, 5);
    for at in 0..20 {
        for v in 0u8..=255 {
            if v == b[at] {
                continue;
            }
            let mut t = b.clone();
            t[at] = v;
            let want = match at {
                0..=15 => Refused::Magic,
                16 | 17 => Refused::Version(u16::from_le_bytes([t[16], t[17]])),
                _ => Refused::Reserved,
            };
            assert_eq!(read(&t), Err(want), "byte {at} to {v:#x}");
        }
    }
}

#[test]
fn every_length_field_value_near_the_truth() {
    let b = sealed(9, 11);
    for (field, truth) in [(20usize, 9u32), (33, 11)] {
        for len in 0..=64u32 {
            let mut t = b.clone();
            t[field..field + 4].copy_from_slice(&len.to_le_bytes());
            assert_eq!(read(&t).is_ok(), len == truth, "field {field} = {len}");
        }
    }
}

#[test]
fn too_little_room_says_how_much() {
    let mut out = [0u8; 10];
    assert_eq!(
        write(&Sealed { report: REPORT, quote: b"q" }, &mut out),
        Err(Refused::Room(28 + REPORT.len() + 1))
    );
}
