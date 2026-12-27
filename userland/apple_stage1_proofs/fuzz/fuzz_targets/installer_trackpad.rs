// NONOS Operating System (AGPL-3.0-or-later)
//! The trackpad file from any text, and from a good list with bytes of it
//! changed: nothing panics; a file made is no longer than the kernel takes,
//! and once behind an object it is found by the stage and opened by the
//! kernel, which changes one byte of it, the number of the interface.

#![no_main]

use apple_stage1_proofs::carry_firmware::find;
use apple_stage1_proofs::firmware_made::LIST;
use apple_stage1_proofs::firmware_modules::MAX_FILE;
use apple_stage1_proofs::installer_firmware::build_manifest::Named;
use apple_stage1_proofs::installer_firmware::{blocks, trackpad};
use apple_stage1_proofs::pad_firmware::image;
use libfuzzer_sys::fuzz_target;

const BASE: u64 = 0x100_0000_0000;

fn digest(b: &[u8]) -> [u8; 32] {
    let mut d = [0u8; 32];
    b.iter().enumerate().for_each(|(i, &x)| d[i % 32] ^= x.wrapping_add(i as u8));
    d
}

fn check(text: &[u8]) {
    let Ok(file) = trackpad::file(text) else { return };
    assert!(file.len() as u64 <= MAX_FILE);
    let hex: String = digest(&file).iter().map(|b| format!("{b:02x}")).collect();
    let named = Named { path: "", build: "25G72" };
    let manifest = blocks::manifest("26.6", &named, &file, &hex).unwrap();
    let object = &text[..text.len() % 9];
    let o = blocks::append(object, &manifest, &file, u64::MAX).unwrap();
    assert!(o.starts_with(object));
    let at = |a: u64| (a - BASE) as usize;
    let f = find(BASE + object.len() as u64, BASE + o.len() as u64, |a| {
        o[at(a)..at(a) + 16].try_into().unwrap()
    });
    let of = |b: Option<(u64, u64)>| b.map(|(a, n)| &o[at(a)..at(a) + n as usize]);
    let got = image(of(f.manifest), of(f.trackpad), 0xff, digest).unwrap();
    let changed: Vec<usize> = (0..got.len()).filter(|&i| got[i] != file[32 + i]).collect();
    assert_eq!(got.len() + 32, file.len());
    assert!(changed.len() == 1 && file[32 + changed[0]] == 0);
}

fuzz_target!(|data: &[u8]| {
    check(data);
    let mut made = LIST.as_bytes().to_vec();
    for edit in data.chunks_exact(3) {
        let at = usize::from(u16::from_le_bytes([edit[0], edit[1]])) % made.len();
        made[at] = edit[2];
    }
    check(&made);
});
