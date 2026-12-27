// NONOS Operating System (AGPL-3.0-or-later)
//! What the installer puts behind a boot object, from an image made here,
//! read back by the stage (carry.rs, carry_evidence.rs, carry_firmware.rs)
//! and by the kernel (pad_firmware.rs with its manifest and header).

use crate::carry::{self, Carried};
use crate::carry_evidence;
use crate::carry_firmware;
use crate::firmware_made::*;
use crate::firmware_modules::{MAX_FILE, MAX_MANIFEST};
use crate::installer_firmware::build_manifest::{trackpad_image, Named};
use crate::installer_firmware::plist::Plist;
use crate::installer_firmware::{blocks, im4p, trackpad};
use crate::pad_firmware::{self, image, NoFirmware};

const BASE: u64 = 0x100_0000_0000;

fn digest(b: &[u8]) -> [u8; 32] {
    let mut h = blake3::Hasher::new();
    h.update(b);
    *h.finalize().as_bytes()
}

fn hex(b: &[u8]) -> String {
    digest(b).iter().map(|b| format!("{b:02x}")).collect()
}

/// A signed object: `stage` bytes, the kernel header and `kernel` bytes, and
/// the two evidence blocks when `evidence`.
fn signed(stage: usize, kernel: usize, evidence: bool) -> Vec<u8> {
    let mut o = vec![0xAA; stage];
    o.extend(carry::MAGIC);
    o.extend((kernel as u64).to_le_bytes());
    o.extend(vec![0xBB; kernel]);
    for magic in [carry_evidence::TRAILER, carry_evidence::RECORD].iter().filter(|_| evidence) {
        o.resize(o.len().next_multiple_of(8), 0);
        o.extend(magic);
        o.extend(33u64.to_le_bytes());
        o.extend([0xCC; 33]);
    }
    o
}

/// The two modules the stage hands over from `loaded`, zeros behind it as in
/// the window of the Mach-O.
fn handed(loaded: &[u8], stage: u64) -> (Option<Vec<u8>>, Option<Vec<u8>>) {
    let mut ram = loaded.to_vec();
    ram.resize(loaded.len().next_multiple_of(8) + 4096, 0);
    let top = BASE + ram.len() as u64;
    let at = |a: u64| (a - BASE) as usize;
    let header = |a: u64| ram[at(a)..at(a) + 16].try_into().unwrap();
    let Ok(Carried::Image { at: k, len }) = carry::find(BASE + stage, &header(BASE + stage), top)
    else {
        panic!("no kernel")
    };
    let e = carry_evidence::find(k + len, top, header).unwrap();
    let f = carry_firmware::find(e.end, top, header);
    let of = |b: Option<(u64, u64)>| b.map(|(a, n)| ram[at(a)..at(a) + n as usize].to_vec());
    (of(f.manifest), of(f.trackpad))
}

#[test]
fn the_blocks_of_the_installer_give_the_kernel_the_firmware() {
    let packed = im4p("mtfw", LIST.as_bytes(), &[]);
    let file = trackpad::file(im4p::parse(&packed).unwrap()).unwrap();
    let list = build_manifest(&[identity("j813ap", "0x8142", "25G72", Some((IMAGE, FIRMWARE)))]);
    let list = Plist::parse(&list).unwrap();
    let named = trackpad_image(&list).unwrap();
    let manifest = blocks::manifest("26.6", &named, &file, &hex(&file)).unwrap();
    let mut want = PAYLOAD.concat();
    want[NUMBER_AT] = 5;
    for evidence in [false, true] {
        for kernel in 1000..1008 {
            let o = signed(0x4000, kernel, evidence);
            let longer = blocks::append(&o, &manifest, &file, u64::MAX).unwrap();
            assert_eq!(longer[..o.len()], o, "what was signed is the front, byte for byte");
            let (m, f) = handed(&longer, 0x4000);
            assert_eq!(image(m.as_deref(), f.as_deref(), 5, digest), Ok(want.clone()));
            assert_eq!(handed(&o, 0x4000), (None, None));
        }
    }
}

#[test]
fn a_byte_changed_in_the_file_behind_the_object_never_reaches_the_trackpad() {
    let file = trackpad::file(LIST.as_bytes()).unwrap();
    let named = Named { path: IMAGE, build: "25G72" };
    let manifest = blocks::manifest("26.6", &named, &file, &hex(&file)).unwrap();
    let o = signed(0x4000, 1000, true);
    let mut longer = blocks::append(&o, &manifest, &file, u64::MAX).unwrap();
    *longer.last_mut().unwrap() ^= 1;
    let (m, f) = handed(&longer, 0x4000);
    let got = image(m.as_deref(), f.as_deref(), 5, digest);
    assert_eq!(got, Err(NoFirmware::Differs));
}

#[test]
fn the_installer_the_stage_and_the_kernel_name_one_file_of_one_size() {
    assert_eq!(blocks::FILE, pad_firmware::FILE);
    assert_eq!(trackpad::MAX_FILE as u64, MAX_FILE);
    let long = "9".repeat(32);
    let named = Named { path: IMAGE, build: &long };
    let most = blocks::manifest(&long, &named, &vec![0; trackpad::MAX_FILE], &hex(b"")).unwrap();
    assert!(most.len() as u64 <= MAX_MANIFEST);
    assert!(crate::firmware_manifest::Manifest::parse(most.as_bytes()).is_ok());
}

#[test]
fn a_file_of_no_size_or_too_long_or_past_the_room_is_not_appended() {
    let append = |file: &[u8], room| blocks::append(&[1; 9], "m", file, room).map(|o| o.len());
    let most = vec![0; trackpad::MAX_FILE + 1];
    // 9 to 16, the header and `m` to 33, to 40, the header, the file.
    assert_eq!(append(&most[1..], u64::MAX), Ok(56 + trackpad::MAX_FILE));
    assert!(append(&most, u64::MAX).is_err() && append(&[], u64::MAX).is_err());
    assert_eq!(append(&[7; 4], 60), Ok(60));
    assert!(append(&[7; 4], 59).is_err());
}

#[test]
fn a_version_the_manifest_cannot_hold_is_refused() {
    let named = |build| Named { path: IMAGE, build };
    for bad in ["", "26 6", "26\n", "26-6", &"9".repeat(33)] {
        assert!(blocks::manifest(bad, &named("25G72"), b"f", &hex(b"f")).is_err(), "{bad:?}");
        assert!(blocks::manifest("26.6", &named(bad), b"f", &hex(b"f")).is_err(), "{bad:?}");
    }
}
