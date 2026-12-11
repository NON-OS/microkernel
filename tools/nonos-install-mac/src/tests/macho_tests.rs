// NONOS Operating System (AGPL-3.0-or-later)
//! The boot object for M4-class and later SoCs, built around the 2132-byte
//! panel probe: byte for byte the wrapper whose output kmutil inspect
//! accepted on the M5 (kcbz 0, kcrz 153141248, kclf 153174016), and the
//! fields iBoot reads from it.

use super::fixture::*;
use super::flow_tests::{record, NONOS, REC};
use super::verify_tests::test_keys;
use crate::flow_stage::macho::{needed, wrap, ENTRY, EXEC_OFF, INFO_OFF, LINK_OFF, SIZE, WINDOW};
use crate::flow_stage::stage;
use crate::guard::MIN_FREE;
use crate::mac::{Mac, Ran};
use crate::verify::sha256_hex;

/// The probe: 512 wfe, then the 21 instructions at 0x800.
fn probe() -> Vec<u8> {
    let mut p = [0x5f, 0x20, 0x03, 0xd5].repeat(512);
    let tail = "494238d529fd42d3011440f9021c40f9032440f963fc41d33f0900f1a000005463fc41d3\
                3f0500f14000005463fc41d3457c039b2600058b04008012244400b83f0006ebc3ffff54\
                9f3f03d55f2003d5ffffff17";
    p.extend((0..tail.len()).step_by(2).map(|i| u8::from_str_radix(&tail[i..i + 2], 16).unwrap()));
    p
}

fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}
fn u64_at(b: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(b[at..at + 8].try_into().unwrap())
}

#[test]
fn the_probe_wraps_byte_for_byte_as_the_object_kmutil_accepted() {
    let p = probe();
    assert_eq!(sha256_hex(&p), "4160d9a476f7ef873ce294cb287d9ede1247188ef82ede81be7546d93d22f36a");
    let m = wrap(&p).unwrap();
    assert_eq!(m.len() as u64, SIZE);
    assert_eq!(sha256_hex(&m), "f61162e34864795134192cf0cf0b40d493c50f66e9ec858de1b2a2eef93526fa");
}

#[test]
fn iboot_finds_the_stage_entry_and_window_where_kmutil_recorded_them() {
    let p = probe();
    let m = wrap(&p).unwrap();
    assert_eq!(&m[..4], &0xFEED_FACFu32.to_le_bytes());
    assert_eq!((u32_at(&m, 4), u32_at(&m, 8), u32_at(&m, 12)), (0x0100_000C, 0xC000_0002, 12));
    assert_eq!(u32_at(&m, 0x8000 + 12), 2, "the member is MH_EXECUTE");
    assert_eq!(&m[EXEC_OFF as usize..][..p.len()], &p[..], "the stage starts __TEXT_EXEC");
    assert_eq!(EXEC_OFF + WINDOW, 153_141_248, "kcrz");
    assert_eq!(LINK_OFF, 153_174_016, "kclf");
    // LC_UNIXTHREAD is the third command: x16 the image base, pc the entry.
    let thread = 32 + 24 + 24;
    assert_eq!(u32_at(&m, thread), 0x5);
    let (x16, pc) = (u64_at(&m, thread + 16 + 16 * 8), u64_at(&m, thread + 16 + 32 * 8));
    assert_eq!((pc - x16, x16), (ENTRY, 0xFFFF_FE00_0701_4000));
    let info = String::from_utf8_lossy(&m[INFO_OFF as usize..][..0x200]);
    assert!(info.contains("<key>_PrelinkInfoDictionary</key>\n\t<array/>"), "{info}");
}

#[test]
fn a_stage_without_its_entry_or_past_the_window_is_not_wrapped() {
    assert!(wrap(&[0u8; 0x800]).is_none());
    assert!(wrap(&vec![0u8; WINDOW as usize + 1]).is_none());
}

#[test]
fn m4_class_and_later_chips_need_the_mach_o() {
    for (brand, needs) in [("Apple M5\n", true), ("Apple M4 Pro", true), ("Apple M10 Max", true)] {
        assert_eq!(needed(brand), needs, "{brand}");
    }
    for brand in ["Apple M1", "Apple M3 Max", "", "Intel(R) Core(TM) i7"] {
        assert!(!needed(brand), "{brand}");
    }
}

/// The recorded Mac answering sysctl as the M5 does.
struct M5<'a>(&'a mut Recorded);

impl Mac for M5<'_> {
    fn run(&mut self, prog: &str, args: &[&str]) -> Ran {
        if prog == "sysctl" {
            return Ran { ok: true, out: b"Apple M5\n".to_vec() };
        }
        self.0.run(prog, args)
    }
    fn interactive(&mut self, prog: &str, args: &[&str]) -> bool {
        self.0.interactive(prog, args)
    }
    fn log(&mut self, line: &str) {
        self.0.log(line)
    }
    fn write(&mut self, path: &str, bytes: &[u8], exec: bool) -> bool {
        self.0.write(path, bytes, exec)
    }
    fn read(&mut self, path: &str) -> Option<Vec<u8>> {
        self.0.read(path)
    }
    fn make_dir(&mut self, path: &str) -> bool {
        self.0.make_dir(path)
    }
    fn write_on(&mut self, device: &str, path: &str, bytes: &[u8], exec: bool) -> bool {
        self.0.write_on(device, path, bytes, exec)
    }
    fn write_private(&mut self, path: &str, bytes: &[u8]) -> bool {
        self.0.write_private(path, bytes)
    }
}

#[test]
fn on_the_m5_stage_writes_the_mach_o_and_the_script_enrols_it_compressed() {
    let mut rec = Recorded::new(&[MACOS.as_slice(), &NONOS].concat(), MIN_FREE, true);
    record(&mut rec, Some("disk3s7"), None);
    let (k, p) = (test_keys(5), probe());
    let staged = stage(&mut M5(&mut rec), &p, &sha256_hex(&p), &k.sign(&p), &k.keys(), "t", REC);
    assert_eq!(staged, Ok(NONOS_GROUP.to_owned()));
    let file = |name: &str| rec.written.iter().find(|w| w.0.ends_with(name)).map(|w| w.1.clone());
    let m = file("/stage1.macho").expect("the Mach-O is written");
    assert_eq!(m, wrap(&p).unwrap());
    assert_eq!(file("/boot.bin").as_deref(), Some(&p[..]), "the verified boot.bin stays beside it");
    let script = String::from_utf8(file("/recovery.sh").unwrap()).unwrap();
    assert!(script.contains(&format!("SHA256=\"{}\"", sha256_hex(&m))), "the Mach-O is checked");
    let compressed = script.contains(" --compress -v \"$SYSTEM\"") && !script.contains("--raw");
    assert!(script.contains("/stage1.macho\"") && compressed);
}
