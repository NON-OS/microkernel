// NONOS Operating System (AGPL-3.0-or-later)
//! `stage` asked to take the trackpad firmware, on a recorded Mac holding
//! files made for the test (firmware_made.rs): the release is checked first
//! and stays whole at the front, the script holds kmutil to the longer
//! object, macOS is only read, and whatever is missing or wrong leaves the
//! install as it is without the firmware, said in one line.

use super::firmware_made::*;
use super::fixture::*;
use super::flow_tests::{never_names_default, record, NONOS, REC};
use super::verify_tests::{object, test_keys};
use crate::flow::Stop;
use crate::flow_firmware::carry;
use crate::flow_stage::macho::{wrap, EXEC_OFF, WINDOW};
use crate::flow_stage::{stage, stage_with_trackpad};
use crate::guard::MIN_FREE;
use crate::mac::{Mac, Ran};
use crate::verify::{sha256_hex, Refused};

const PREBOOT: &str = "/System/Volumes/Preboot";
const VERSION: &str = "/System/Library/CoreServices/SystemVersion.plist";

fn restore(name: &str) -> String {
    format!("{PREBOOT}/{DEFAULT_GROUP}/restore/{name}")
}

/// The recorded Mac answering as the M5, with the files of macOS: every file
/// read is kept.
struct M5 {
    mac: Recorded,
    model: &'static str,
    brand: &'static str,
    read: Vec<String>,
}

impl M5 {
    fn new() -> Self {
        let mut vols = [MACOS.as_slice(), &NONOS].concat();
        vols[1].4 = Some(PREBOOT);
        let mut mac = Recorded::new(&vols, MIN_FREE, true);
        record(&mut mac, Some("disk3s7"), None);
        let ours = identity("j813ap", "0x8142", "25G72", Some((IMAGE, FIRMWARE)));
        let files = [
            (VERSION.into(), system_version("26.6", "25G72").into_bytes()),
            (restore("BuildManifest.plist"), build_manifest(&[ours]).into_bytes()),
            (restore(IMAGE), im4p("mtfw", LIST.as_bytes(), &[])),
        ];
        mac.files.extend(files);
        M5 { mac, model: "Mac17,3\n", brand: "Apple M5\n", read: Vec::new() }
    }

    fn put(mut self, path: &str, bytes: Vec<u8>) -> Self {
        self.mac.files.insert(path.into(), bytes);
        self
    }

    /// What `stage` writes for `object`, the firmware asked for or not.
    fn stage(&mut self, object: &[u8], trackpad: bool) -> Vec<(String, Vec<u8>, bool)> {
        let k = test_keys(5);
        let run = if trackpad { stage_with_trackpad } else { stage };
        let r = run(self, object, &sha256_hex(object), &k.sign(object), &k.keys(), "t", REC);
        assert_eq!(r, Ok(NONOS_GROUP.to_owned()));
        self.mac.written.clone()
    }

    /// The object with the firmware behind it, in `room`, without staging it.
    fn carry(&mut self, room: u64) -> Option<Vec<u8>> {
        let (running, all) =
            (crate::flow::running(self).unwrap(), crate::flow::list(self, "").unwrap());
        carry(self, &object(), &running, &all, room)
    }

    fn said(&self, what: &str) -> usize {
        self.mac.logged.iter().filter(|l| l.contains(what)).count()
    }
}

impl Mac for M5 {
    fn run(&mut self, prog: &str, args: &[&str]) -> Ran {
        let said = match (prog, args) {
            ("sysctl", ["-n", "hw.model"]) => self.model,
            ("sysctl", ["-n", "machdep.cpu.brand_string"]) => self.brand,
            _ => return self.mac.run(prog, args),
        };
        Ran { ok: true, out: said.into() }
    }
    fn interactive(&mut self, prog: &str, args: &[&str]) -> bool {
        self.mac.interactive(prog, args)
    }
    fn log(&mut self, line: &str) {
        self.mac.log(line)
    }
    fn write(&mut self, path: &str, bytes: &[u8], exec: bool) -> bool {
        self.mac.write(path, bytes, exec)
    }
    fn read(&mut self, path: &str) -> Option<Vec<u8>> {
        self.read.push(path.to_owned());
        self.mac.read(path)
    }
    fn make_dir(&mut self, path: &str) -> bool {
        self.mac.make_dir(path)
    }
    fn write_on(&mut self, device: &str, path: &str, bytes: &[u8], exec: bool) -> bool {
        self.mac.write_on(device, path, bytes, exec)
    }
    fn write_private(&mut self, path: &str, bytes: &[u8]) -> bool {
        self.mac.write_private(path, bytes)
    }
}

fn file(written: &[(String, Vec<u8>, bool)], name: &str) -> Vec<u8> {
    written.iter().find(|w| w.0.ends_with(name)).unwrap_or_else(|| panic!("no {name}")).1.clone()
}

#[test]
fn the_release_stays_at_the_front_and_the_script_pins_the_longer_object() {
    let o = object();
    let mut mac = M5::new();
    let written = mac.stage(&o, true);
    assert_eq!(file(&written, "/boot.bin"), o, "the release is staged as it was signed");
    let macho = file(&written, "/stage1.macho");
    let carried = &macho[EXEC_OFF as usize..];
    assert_eq!(carried[..o.len()], o, "the release is the front of what iBoot enters");
    let at = o.len().next_multiple_of(8);
    assert!(carried[o.len()..at].iter().all(|&b| b == 0));
    assert_eq!(&carried[at..at + 8], b"NONOSFWM");
    let script = String::from_utf8(file(&written, "/recovery.sh")).unwrap();
    assert!(script.contains(&format!("SHA256=\"{}\"", sha256_hex(&macho))));
    assert!(!script.contains(&sha256_hex(&wrap(&o).unwrap())));
    assert_eq!(mac.said("no release signature covers it"), 1);
    assert_eq!(mac.said("no trackpad firmware"), 0);
}

#[test]
fn macos_is_only_read() {
    let mut mac = M5::new();
    let plain = M5::new().stage(&object(), false);
    let written = mac.stage(&object(), true);
    let paths = |w: &[(String, Vec<u8>, bool)]| w.iter().map(|w| w.0.clone()).collect::<Vec<_>>();
    assert_eq!(paths(&written), paths(&plain), "nothing is written that stage does not write");
    let preboot: Vec<_> = mac.mac.ran.iter().filter(|c| c.contains("disk3s2")).collect();
    assert_eq!(preboot, ["diskutil info -plist disk3s2"]);
    let macos: Vec<_> = mac.read.iter().filter(|p| !p.ends_with("install-record.txt")).collect();
    let want = [VERSION.into(), restore("BuildManifest.plist"), restore(IMAGE)];
    assert_eq!(macos, want.iter().collect::<Vec<_>>());
    never_names_default(&mac.mac);
}

#[test]
fn not_asked_for_nothing_of_it_is_read_or_said() {
    let mut mac = M5::new();
    let written = mac.stage(&object(), false);
    assert_eq!(file(&written, "/stage1.macho"), wrap(&object()).unwrap());
    assert!(mac.read.iter().all(|p| p.ends_with("install-record.txt")), "{:?}", mac.read);
    assert_eq!(mac.said("trackpad"), 0);
}

#[test]
fn a_release_that_does_not_verify_stops_before_macos_is_read() {
    let (o, k) = (object(), test_keys(5));
    let mut bad = k.sign(&o);
    bad[60] ^= 1;
    let mut mac = M5::new();
    let r = stage_with_trackpad(&mut mac, &o, &sha256_hex(&o), &bad, &k.keys(), "t", REC);
    assert_eq!(r, Err(Stop::Verify(Refused::Signature { ed25519: false, mldsa65: true })));
    assert!(mac.read.is_empty() && mac.mac.ran.is_empty() && mac.mac.written.is_empty());
}

#[test]
fn whatever_is_missing_or_wrong_is_said_in_one_line_and_leaves_the_plain_install() {
    let without = |path: &str| {
        let mut m = M5::new();
        m.mac.files.remove(path).unwrap();
        m
    };
    let two = |other: &str| {
        let image = |p| identity("j813ap", "0x8142", "25G72", Some((p, FIRMWARE)));
        build_manifest(&[image(IMAGE), image(other)]).into_bytes()
    };
    let mut air = M5::new();
    air.model = "Mac16,12\n";
    let mut unmounted = M5::new();
    unmounted.mac.vols[1].4 = None;
    let mut twice = M5::new();
    twice.mac.vols[3].2 = &["Preboot"];
    let manifest = restore("BuildManifest.plist");
    let long = vec![b' '; (4 << 20) + 1];
    let packed = im4p("mtfw", LIST.as_bytes(), &element(0x30, &element(2, &[1])));
    let cases = [
        (air, "this Mac is not the MacBook Air M5"),
        (unmounted, "the Preboot volume of macOS is not mounted"),
        (twice, "the Preboot volume of macOS is not mounted"),
        (without(VERSION), "the version of macOS cannot be read"),
        (without(&manifest), "the build manifest of macOS cannot be read"),
        (M5::new().put(&manifest, two("Firmware/Other.im4p")), "names two trackpad images"),
        (M5::new().put(VERSION, system_version("26.7", "25H10").into()), "is of another build"),
        (without(&restore(IMAGE)), "the trackpad image of macOS cannot be read"),
        (M5::new().put(&restore(IMAGE), long), "the trackpad image of macOS cannot be read"),
        (M5::new().put(&restore(IMAGE), b"IM4P".to_vec()), "is not in the form"),
        (M5::new().put(&restore(IMAGE), packed), "the trackpad image is packed"),
    ];
    let staged = without(&restore(IMAGE)).stage(&object(), true);
    assert!(staged == M5::new().stage(&object(), false));
    for (mut mac, why) in cases {
        assert!(mac.carry(WINDOW).is_none(), "{why}");
        let said: Vec<_> = mac.mac.logged.iter().filter(|l| l.contains("trackpad")).collect();
        assert!(said.len() == 1 && said[0].contains(why), "{why}: {said:?}");
        assert!(said[0].starts_with("no trackpad firmware: "), "{said:?}");
    }
}

#[test]
fn a_mac_that_takes_boot_bin_as_it_is_gets_no_firmware() {
    let mut mac = M5::new();
    mac.brand = "Apple M3\n";
    let written = mac.stage(&object(), true);
    assert!(written.iter().all(|w| !w.0.ends_with("stage1.macho")));
    assert_eq!(file(&written, "/boot.bin"), object());
    assert_eq!(mac.said("no trackpad firmware"), 1);
}

#[test]
fn an_object_without_room_for_it_is_left_as_it_is() {
    let mut mac = M5::new();
    let len = mac.carry(WINDOW).unwrap().len();
    assert_eq!(mac.carry(len as u64).map(|o| o.len()), Some(len));
    assert!(mac.carry(len as u64 - 1).is_none());
    assert_eq!(mac.said("the boot object has no room"), 1);
}
