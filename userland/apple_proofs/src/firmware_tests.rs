// NONOS Operating System (AGPL-3.0-or-later)
//! The firmware manifest and the multi-touch file: a manifest in form
//! lists its files and the macOS they came from; one out of form in any
//! line, field, name or count is refused whole; a file goes to a device
//! only when listed with its size and hash; and a HIDF file gives its
//! payload, with the interface byte set, only when its header holds.

use crate::apple::firmware_hidf::*;
use crate::apple::firmware_manifest::*;

/// A stand-in for SHA-256: the tests are about what is compared.
fn digest(b: &[u8]) -> [u8; 32] {
    let mut d = [0u8; 32];
    b.iter().enumerate().for_each(|(i, &x)| d[i % 32] ^= x.wrapping_add(i as u8));
    d
}

fn hex(d: [u8; 32]) -> String {
    d.iter().map(|b| format!("{b:02x}")).collect()
}

fn manifest(files: &[(&[u8], &str)]) -> String {
    let mut m = String::from("NONOS-FIRMWARE 1\nmacos 26.5 25F71\n");
    for (bytes, name) in files {
        m += &format!("file {} {} {}\n", hex(digest(bytes)), bytes.len(), name);
    }
    m
}

#[test]
fn a_listed_file_of_its_size_and_hash_passes_and_nothing_else() {
    let fw = b"HIDF....payload".as_slice();
    let text = manifest(&[(fw, "tpmtfw-j813.bin")]);
    let m = Manifest::parse(text.as_bytes()).unwrap();
    assert_eq!(m.macos, ("26.5", "25F71"));
    assert_eq!(m.check("tpmtfw-j813.bin", fw, digest), Ok(()));
    assert_eq!(m.check("other.bin", fw, digest), Err(Refused::NotListed));
    assert_eq!(
        m.check("tpmtfw-j813.bin", &fw[1..], digest),
        Err(Refused::Size { want: 15, got: 14 })
    );
    let mut changed = fw.to_vec();
    changed[3] ^= 1;
    assert_eq!(m.check("tpmtfw-j813.bin", &changed, digest), Err(Refused::Hash));
}

#[test]
fn a_manifest_out_of_form_anywhere_is_refused_whole() {
    let good = manifest(&[(b"a", "a.bin")]);
    let h = hex(digest(b"a"));
    let bad = [
        ("NONOS-FIRMWARE 2\nmacos 1 2\n".to_string(), 1),
        ("NONOS-FIRMWARE 1\n".to_string(), 2),
        ("NONOS-FIRMWARE 1\nmacos 26.5\n".to_string(), 2),
        ("NONOS-FIRMWARE 1\nmacos 26/5 x\n".to_string(), 2),
        (good.clone() + &format!("file {} 1 ../a\n", h), 4),
        (good.clone() + &format!("file {} 1 A.bin\n", h), 4),
        (good.clone() + &format!("file {} 1 a.bin\n", h), 4),
        (good.clone() + &format!("file {} +1 b.bin\n", h), 4),
        (good.clone() + &format!("file {} 1 b.bin\n", "AB".repeat(32)), 4),
        (good.clone() + &format!("file {} 1 b.bin extra\n", h), 4),
        (good.clone() + &format!("file {} 1 {}\n", h, "x".repeat(65)), 4),
        (good.replace('\n', "\r\n"), 1),
    ];
    for (text, line) in bad {
        assert_eq!(Manifest::parse(text.as_bytes()), Err(Refused::Manifest(line)), "{text:?}");
    }
    let many: Vec<(&[u8], String)> = (0..17).map(|i| (&b"a"[..], format!("f{i}"))).collect();
    let refs: Vec<(&[u8], &str)> = many.iter().map(|(b, n)| (*b, n.as_str())).collect();
    assert_eq!(Manifest::parse(manifest(&refs).as_bytes()), Err(Refused::Manifest(19)));
    assert_eq!(Manifest::parse(&[b'x'; 4097]), Err(Refused::Manifest(0)));
    assert_eq!(Manifest::parse(&[0xff, 0xfe]), Err(Refused::Manifest(0)));
}

fn hidf(hdr_len: u32, len: u32, at: u32, payload: &[u8]) -> Vec<u8> {
    let mut f = Vec::new();
    for w in [MAGIC, VERSION, hdr_len, len, at] {
        f.extend(w.to_le_bytes());
    }
    f.resize(hdr_len as usize, 0);
    f.extend_from_slice(payload);
    f
}

#[test]
fn a_hidf_file_gives_its_payload_only_when_its_header_holds() {
    let mut out = [0u8; 16];
    let f = hidf(32, 4, 2, &[1, 2, 3, 4]);
    assert_eq!(payload(&f, 7, &mut out), Ok(4));
    assert_eq!(out[..4], [1, 2, 7, 4], "the interface byte set");
    assert_eq!(payload(&hidf(32, 4, 0, &[1, 2, 3, 4]), 7, &mut out), Ok(4));
    assert_eq!(out[..4], [1, 2, 3, 4], "offset 0 leaves it");
    assert_eq!(payload(&f[..19], 7, &mut out), Err(HidfError::Short));
    let mut wrong = f.clone();
    wrong[0] ^= 1;
    assert!(matches!(payload(&wrong, 7, &mut out), Err(HidfError::Magic(_))));
    wrong = f.clone();
    wrong[4] = 2;
    assert_eq!(payload(&wrong, 7, &mut out), Err(HidfError::Version(2)));
    for bad in [hidf(16, 4, 0, &[0; 4]), hidf(32, 5, 0, &[0; 4]), hidf(32, 4, 4, &[0; 4])] {
        assert_eq!(payload(&bad, 7, &mut out), Err(HidfError::Bounds));
    }
    assert_eq!(payload(&f, 7, &mut [0u8; 3]), Err(HidfError::Bounds), "past the caller's buffer");
}

#[test]
fn each_length_is_taken_to_its_bound_and_not_past_it() {
    let h = hex(digest(b"a"));
    let text = |macos: &str, hash: &str, name: &str| {
        format!("NONOS-FIRMWARE 1\nmacos {macos} 25F71\nfile {hash} 1 {name}\n")
    };
    assert!(Manifest::parse(text(&"2".repeat(32), &h, &"x".repeat(64)).as_bytes()).is_ok());
    for (bad, line) in [
        (text(&"2".repeat(33), &h, "a"), 2),
        (text("26.5", &h, &"x".repeat(65)), 3),
        (text("26.5", &h[..62], "a"), 3),
        (text("26.5", &h[..63], "a"), 3),
        (text("26.5", "", "a"), 3),
        (text("26.5", &(h.clone() + "00"), "a"), 3),
    ] {
        assert_eq!(Manifest::parse(bad.as_bytes()), Err(Refused::Manifest(line)), "{bad:?}");
    }
    // At the bound the text is read, and refused for its first line.
    assert_eq!(Manifest::parse(&[b'x'; 4096]), Err(Refused::Manifest(1)));
}
