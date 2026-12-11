// NONOS Operating System (AGPL-3.0-or-later)
//! A firmware manifest and a multi-touch file from any bytes: nothing
//! panics; a manifest accepted holds at most 16 files of names in form,
//! none twice; a file passes only as a listed name of the recorded size
//! and hash; and a HIDF payload lies inside its file and the caller
//! buffer.

#![no_main]

use apple_proofs::apple::firmware_hidf::payload;
use apple_proofs::apple::firmware_manifest::*;
use libfuzzer_sys::fuzz_target;

fn digest(b: &[u8]) -> [u8; 32] {
    let mut d = [0u8; 32];
    b.iter().enumerate().for_each(|(i, &x)| d[i % 32] ^= x.wrapping_add(i as u8));
    d
}

fuzz_target!(|data: &[u8]| {
    let Some((&split, rest)) = data.split_first() else { return };
    let (text, file) = rest.split_at(usize::from(split).min(rest.len()));
    if let Ok(m) = Manifest::parse(text) {
        let names: Vec<&str> = text
            .split(|&b| b == b'\n')
            .filter_map(|l| core::str::from_utf8(l).ok())
            .filter_map(|l| l.strip_prefix("file "))
            .filter_map(|l| l.split(' ').nth(2))
            .collect();
        assert!(names.len() <= FILES_MAX);
        for (i, n) in names.iter().enumerate() {
            assert!(!names[..i].contains(n), "a name twice");
            let e = m.entry(n).expect("every file line is an entry");
            assert!(n.len() <= NAME_MAX && !n.contains('/'));
            let ok = m.check(n, file, digest).is_ok();
            assert_eq!(ok, e.size == file.len() as u64 && e.sha256 == digest(file));
        }
    }
    let mut out = vec![0u8; usize::from(split)];
    if let Ok(n) = payload(file, split, &mut out) {
        assert!(n <= out.len() && n + 20 <= file.len());
    }
});
