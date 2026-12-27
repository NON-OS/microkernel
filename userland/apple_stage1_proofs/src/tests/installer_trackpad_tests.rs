// NONOS Operating System (AGPL-3.0-or-later)
//! The file the installer writes from the list in the trackpad image: byte
//! for byte the one written out by hand (firmware_made.rs), opened by the
//! parser of the kernel, and nothing for a list it does not know.

use crate::firmware_hidf::payload;
use crate::firmware_made::{LIST, NUMBER_AT, PAYLOAD};
use crate::installer_firmware::trackpad::{file, MAX_FILE};

/// A list whose one step has `interface` for its interface, and `rest` after.
fn list(interface: &str, rest: &str) -> String {
    format!(
        "<dict><key>C1FD1,4</key><array><dict><key>Type</key><string>Config</string><key>Config\
         </key><dict><key>Interface Config</key><array>{interface}</array></dict></dict>{rest}\
         </array></dict>"
    )
}

fn step(value: &str) -> String {
    format!("<dict><key>Type</key><string>x</string><key>v</key>{value}</dict>")
}

const ONE: &str = "<dict><key>bInterfaceNumber</key><integer>1</integer></dict>";

/// What `value` is written as, after its key at the end of the file.
fn written(value: &str) -> Option<Vec<u8>> {
    let base = file(list(ONE, &step("<array/>")).as_bytes()).unwrap();
    let f = file(list(ONE, &step(value)).as_bytes()).ok()?;
    Some(f[base.len() - 1..].to_vec())
}

#[test]
fn the_list_is_written_byte_for_byte_and_opened_by_the_kernel() {
    let want = PAYLOAD.concat();
    let f = file(LIST.as_bytes()).unwrap();
    let words: Vec<u32> =
        f[..32].chunks(4).map(|w| u32::from_le_bytes(w.try_into().unwrap())).collect();
    let magic = u32::from_le_bytes(*b"HIDF");
    assert_eq!(words, [magic, 1, 32, want.len() as u32, NUMBER_AT as u32, 0, 0, 0]);
    assert_eq!(f[32..], want);
    let mut out = vec![0; f.len()];
    assert_eq!(payload(&f, 9, &mut out), Ok(want.len()));
    let mut told = want;
    told[NUMBER_AT] = 9;
    assert_eq!(out[..told.len()], told);
    assert_eq!(file(&[LIST.as_bytes(), &[0, 0]].concat()), Ok(f), "zeros at the end are padding");
}

#[test]
fn each_value_is_written_in_its_shortest_form() {
    let text = |n: usize| format!("<string>{}</string>", "s".repeat(n));
    for (value, head) in [
        ("<integer>23</integer>", &[23][..]),
        ("<integer>24</integer>", &[0x18, 24]),
        ("<integer>255</integer>", &[0x18, 255]),
        ("<integer>256</integer>", &[0x19, 1, 0]),
        ("<integer>65535</integer>", &[0x19, 255, 255]),
        ("<integer>65536</integer>", &[0x1a, 0, 1, 0, 0]),
        ("<true/>", &[0xf5]),
        ("<false/>", &[0]),
        ("<dict/>", &[0xa0]),
        (&text(22), &[0x77, b's']),
        (&text(23), &[0x78, 24, b's']),
        (&text(254), &[0x78, 255, b's']),
    ] {
        let w = written(value).unwrap();
        assert_eq!(w[..head.len()], *head, "{value}");
    }
    assert!(written(&text(255)).is_none());
}

#[test]
fn an_interface_without_a_number_gets_one_at_its_end() {
    let f = file(list("<dict><key>a</key><true/></dict>", "").as_bytes()).unwrap();
    assert!(f.ends_with(b"\xa2\x62a\0\xf5\x71bInterfaceNumber\0\x00"));
    let at = u32::from_le_bytes(f[16..20].try_into().unwrap()) as usize;
    assert_eq!(32 + at, f.len() - 1);
}

#[test]
fn data_starts_at_a_multiple_of_four_whatever_is_before_it() {
    for n in 1..9 {
        let rest =
            step(&format!("<string>{}</string>", "s".repeat(n))) + &step("<data>/v8B</data>");
        let f = file(list(ONE, &rest).as_bytes()).unwrap();
        assert!(f.ends_with(b"\x59\x00\x03\xfe\xff\x01") && (f.len() - 3).is_multiple_of(4), "{n}");
    }
}

#[test]
fn a_list_the_source_cited_does_not_write_is_refused() {
    let many = |n: usize, one: &str| one.repeat(n);
    let keys = |n: usize| (0..n).map(|i| format!("<key>{i}</key><true/>")).collect::<String>();
    assert!(written(&format!("<array>{}</array>", many(23, "<true/>"))).is_some());
    assert!(written(&format!("<array>{}</array>", many(24, "<true/>"))).is_none());
    assert!(written(&format!("<dict>{}</dict>", keys(15))).is_some());
    assert!(written(&format!("<dict>{}</dict>", keys(16))).is_none());
    assert!(written("<real>1</real>").is_none());
    assert!(written("<integer>-1</integer>").is_none());
    let data = |n: usize| format!("<data>{}</data>", "AAAA".repeat(n));
    assert!(written(&data(21_845)).is_some() && written(&data(21_846)).is_none());
    for (what, bad) in [
        ("no interface", list("", "")),
        ("two interfaces", list(&many(2, ONE), "")),
        ("an interface that is no dict", list("<true/>", "")),
        ("only the recorder", list(&ONE.replace("bInterfaceNumber", "HIDRecorder Descriptor"), "")),
        ("a step without a type", list(ONE, "<dict/>")),
        ("a step without its list", list(ONE, "").replace("Interface Config", "Other")),
        ("another trackpad", list(ONE, "").replace("C1FD1,4", "C1FD1,5")),
        ("not ASCII", list(ONE, &step("<string>\u{e9}</string>"))),
    ] {
        assert!(file(bad.as_bytes()).is_err(), "{what}");
    }
    assert!(file(b"").is_err() && file(&[0; 8]).is_err() && file(&[0xff]).is_err());
}

#[test]
fn a_file_grows_no_longer_than_the_kernel_takes() {
    // Data that comes again: a short text for a file of any size.
    let kept = format!("<data ID=\"1\">{}</data>", "AAAA".repeat(21_845));
    let again = |n: usize| {
        let more = "<data IDREF=\"1\"/>".repeat(n);
        list(ONE, &step(&format!("<array>{kept}{more}</array>")))
    };
    let most = file(again(14).as_bytes()).unwrap();
    assert!(most.len() <= MAX_FILE && most.len() > MAX_FILE - 70_000);
    assert!(file(again(15).as_bytes()).is_err());
}
