// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The screens as plain lines for the serial console, against golden
//! files (golden/*.txt). `TUI_BLESS=1 cargo test` writes them again after a
//! deliberate change; the diff is then reviewed like code.

use crate::tui::model::{
    Check, Entry, EntryKind, Machine, Menu, Need, Outcome, Refusal, Release, State, Verify,
};
use crate::tui::text::{self, Sink, WIDTH};

pub(super) struct Lines(pub Vec<String>);

impl Sink for Lines {
    fn line(&mut self, s: &[u8]) {
        self.0.push(s.iter().map(|&b| b as char).collect());
    }
}

pub(super) fn golden(name: &str, lines: &Lines) {
    let got = lines.0.join("\n") + "\n";
    let path = format!("{}/src/tui_tests/golden/{name}.txt", env!("CARGO_MANIFEST_DIR"));
    if std::env::var_os("TUI_BLESS").is_some() {
        std::fs::write(&path, &got).expect("write golden");
    }
    let want = std::fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(
        got, want,
        "{name} differs from {path}; TUI_BLESS=1 writes it after a deliberate change"
    );
    for l in &lines.0 {
        assert!(l.chars().count() <= WIDTH, "{name}: a line past {WIDTH} columns: {l}");
        assert_eq!(l.trim_end(), l, "{name}: trailing spaces");
    }
}

const RELEASE: Release<'static> = Release { version: b"0.9.4", channel: b"beta" };

/// The machine of a QEMU guest with OVMF, Secure Boot off and swtpm.
pub(super) const MACHINE: Machine<'static> = Machine {
    secure_boot: Some(false),
    platform_key: Some(false),
    signature_db: Some(false),
    tpm: Some(true),
    rollback_counter: Some(true),
    hardware_rng: Some(true),
    release_keys: Some(2),
    self_test: Some(true),
    umip: Some(true),
    build_floor: Some(b"STANDARD"),
    boot_from: Some(b"THIS DISK"),
    display: Some((1920, 1080)),
};

const BASE: [Need<'static>; 3] = [
    Need { name: b"crypto self-test", met: true },
    Need { name: b"signing keys", met: true },
    Need { name: b"hardware RNG", met: true },
];
const HARD: [Need<'static>; 7] = [
    BASE[0],
    BASE[1],
    BASE[2],
    Need { name: b"Secure Boot", met: false },
    Need { name: b"PK", met: false },
    Need { name: b"db", met: false },
    Need { name: b"TPM 2.0", met: true },
];
const STD: &[u8] = b"ED25519 \xB7 ML-DSA-65 \xB7 STARK \xB7 ROLLBACK \xB7 RNG";

/// The entries of bootmenu/entries.rs, word for word.
pub(super) const ENTRIES: [Entry<'static>; 8] = [
    boot(
        b"Standard",
        b"Boots when the kernel is signed, attested and current.",
        STD,
        b"standard",
        &BASE,
    ),
    boot(
        b"Hardened",
        b"Standard, and refuses to boot without Secure Boot and a TPM.",
        b"STANDARD + SECURE BOOT \xB7 PK \xB7 DB \xB7 TPM 2.0",
        b"hardened",
        &HARD,
    ),
    boot(b"Safe Mode", b"No network, no audio, no optional apps.", STD, b"standard", &BASE),
    boot(b"Air-Gapped", b"No network driver or service starts.", STD, b"standard", &BASE),
    boot(b"Recovery", b"A terminal and files. No network, no setup.", STD, b"standard", &BASE),
    boot(
        b"Install N\xD8NOS",
        b"Writes to the disk you choose, after you confirm.",
        STD,
        b"standard",
        &BASE,
    ),
    Entry {
        label: b"No DMA protection",
        about: b"Devices may read and write all memory. Only with no IOMMU. Enter switches it.",
        spec: b"OFF: ONE DISK AND ONE DISPLAY \xB7 KEPT ON THIS MACHINE",
        kind: EntryKind::Toggle { on: false },
        policy: None,
        needs: &[],
        danger: true,
    },
    Entry {
        label: b"Shut down",
        about: b"Power off.",
        spec: b"",
        kind: EntryKind::Power,
        policy: None,
        needs: &[],
        danger: false,
    },
];

const fn boot(
    label: &'static [u8],
    about: &'static [u8],
    spec: &'static [u8],
    policy: &'static [u8],
    needs: &'static [Need<'static>],
) -> Entry<'static> {
    Entry { label, about, spec, kind: EntryKind::Boot, policy: Some(policy), needs, danger: false }
}

pub(super) fn menu(sel: usize, remaining_s: u32, detail: bool) -> Menu<'static> {
    Menu {
        release: RELEASE,
        machine: MACHINE,
        entries: &ENTRIES,
        sel,
        default: 0,
        remaining_s,
        total_s: 10,
        detail,
    }
}

fn run(f: impl FnOnce(&mut Lines)) -> Lines {
    let mut l = Lines(Vec::new());
    f(&mut l);
    l
}

#[test]
fn the_menu_counts_down_on_the_default() {
    golden("menu", &run(|l| text::menu(l, &menu(0, 7, false))));
}

#[test]
fn the_detail_names_what_this_machine_misses() {
    let out = run(|l| text::menu(l, &menu(1, 0, true)));
    golden("menu-detail", &out);
    assert!(out.0.iter().any(|l| l.contains("refused here: Secure Boot, PK, db")));
    assert!(out.0.iter().any(|l| l == "timer held"));
}

#[test]
fn a_fact_with_no_source_is_not_written() {
    let mut m = menu(0, 7, false);
    m.machine = Machine::default();
    let out = run(|l| text::menu(l, &m));
    assert!(!out.0.iter().any(|l| l.starts_with("machine")), "no facts, no machine line");
    m.machine = Machine { tpm: Some(true), ..Machine::default() };
    let out = run(|l| text::menu(l, &m));
    let facts: Vec<_> = out.0.iter().filter(|l| l.starts_with("machine")).collect();
    assert_eq!(facts, vec!["machine  tpm 2.0 measuring"]);
}

fn checks(n: usize, last: State) -> [Check<'static>; 5] {
    let names: [&[u8]; 5] = [b"MEASURE", b"SIGNATURE", b"ROLLBACK", b"PROOF", b"IMAGE"];
    let values: [&[u8]; 5] = [
        b"9b41f2c0a3d7e07c",
        b"ED25519 \xB7 ML-DSA-65",
        b"INDEX 9 \xB7 FLOOR 9",
        b"STARK \xB7 FORMAT 8",
        b"6 SEGMENTS",
    ];
    let ms = [6, 11, 2, 28, 9];
    core::array::from_fn(|i| {
        let state = if i < n {
            State::Passed
        } else if i == n {
            last
        } else {
            State::Pending
        };
        let settled = matches!(state, State::Passed | State::Refused);
        let at: u32 = ms[..=i].iter().sum();
        Check {
            label: names[i],
            value: values[i],
            state,
            ms: settled.then_some(ms[i]),
            at_ms: settled.then_some(at + 40),
        }
    })
}

#[test]
fn checks_stream_as_they_run() {
    let c = checks(3, State::Running);
    let v = Verify {
        release: RELEASE,
        checks: &c,
        outcome: Outcome::Running,
        elapsed_ms: None,
        display: None,
    };
    golden("verify-running", &run(|l| text::verify(l, &v)));
}

#[test]
fn a_verified_boot_gives_its_total() {
    let c = checks(5, State::Passed);
    let v = Verify {
        release: RELEASE,
        checks: &c,
        outcome: Outcome::Verified,
        elapsed_ms: Some(96),
        display: Some((1920, 1080)),
    };
    let out = run(|l| text::verify(l, &v));
    golden("verify-complete", &out);
    assert_eq!(out.0.last().unwrap(), "verified \u{b7} 5 of 5 passed \u{b7} 96 ms");
}

/// A machine without a TPM leaves the rollback floor out, and the total never
/// calls that kernel verified.
#[test]
fn a_check_left_out_is_not_called_verified() {
    let mut c = checks(5, State::Passed);
    c[2].state = State::Unchecked;
    c[2].value = b"14, no TPM floor";
    let v = Verify {
        release: RELEASE,
        checks: &c,
        outcome: Outcome::Verified,
        elapsed_ms: Some(96),
        display: None,
    };
    let out = run(|l| text::verify(l, &v));
    assert_eq!(out.0.last().unwrap(), "checked \u{b7} 4 of 5 passed \u{b7} 96 ms");
    assert!(out.0.iter().any(|l| l.contains("not checked") && l.contains("no TPM floor")));
    assert!(!out.0.iter().any(|l| l.contains("verified")));
}

#[test]
fn a_refusal_says_what_happened_and_what_to_do() {
    let c = checks(3, State::Refused);
    let v = Verify {
        release: RELEASE,
        checks: &c,
        outcome: Outcome::Refused(3),
        elapsed_ms: Some(87),
        display: None,
    };
    let r = Refusal {
        title: b"The kernel STARK attestation failed",
        what: b"Its STARK proof or its path did not verify against the root enrolled in this loader. The kernel is not the one this release enrolled.",
        remedy: b"Use the loader and kernel of one release together, and write the boot media again.",
        reason: b"Kernel self-attestation invalid",
        checks: Some(v),
        restart_in_s: Some(30),
    };
    let out = run(|l| text::refusal(l, &r));
    golden("refusal", &out);
    assert!(out.0.iter().any(|l| l.contains("PROOF") && l.contains("REFUSED")));
    assert!(
        !out.0.iter().any(|l| l.contains("IMAGE") && l.contains("passed")),
        "nothing after the refusal passed"
    );
}

#[test]
fn a_refusal_before_the_checks_stands_alone() {
    let r = Refusal {
        title: b"Boot stopped",
        what: b"The loader stopped before running anything it could not verify. The reason it gave is below.",
        remedy: b"Take a photo of this screen, with the reason, and report it.",
        reason: b"Secure Boot required",
        checks: None,
        restart_in_s: None,
    };
    let out = run(|l| text::refusal(l, &r));
    assert_eq!(out.0[0], "== boot refused ==");
    assert!(!out.0.iter().any(|l| l.contains("restart in")));
}

#[test]
fn an_entry_that_boots_nothing_is_never_ready_or_refused() {
    assert_eq!(ENTRIES[6].ready(), None);
    assert_eq!(ENTRIES[7].ready(), None);
    assert_eq!(ENTRIES[0].ready(), Some(true));
    assert_eq!(ENTRIES[1].ready(), Some(false));
    assert_eq!(ENTRIES[1].missing().collect::<Vec<_>>(), vec![&b"Secure Boot"[..], b"PK", b"db"]);
}

/// A line names the sign the display draws: every byte the fonts keep a sign
/// of their own at has that sign on the serial line too.
#[test]
fn a_sign_of_the_fonts_is_the_same_on_a_line() {
    let fonts = include_str!("../../../assets/fonts/make_outlines.py");
    let from = fonts.find("EXTRA = {").expect("the table") + "EXTRA = {".len();
    let table = &fonts[from..from + fonts[from..].find('}').expect("its end")];
    let mut signs = 0;
    for entry in table.split(',') {
        let (code, sign) = entry.trim().split_once(": ").expect("code: sign");
        let code = u8::from_str_radix(code.trim_start_matches("0x"), 16).expect("a byte");
        let sign = sign.trim_matches('"').chars().next().expect("a sign");
        assert_eq!(char::from_u32(text::code_point(code) as u32), Some(sign), "{code:#x}");
        signs += 1;
    }
    assert_eq!(signs, 13);
    assert!((0x20..0x7F).all(|b| text::code_point(b) == b as u16));
}
