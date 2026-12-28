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

//! No loader code opens a protocol EXCLUSIVE but the GOP mode code. Such an
//! open makes the firmware stop every driver that holds the protocol
//! BY_DRIVER (UEFI OpenProtocol): on a console device it takes the device out
//! of ConIn or ConOut for the rest of the boot. Keys are read from ConIn and
//! lines written to ConOut, through the system table, with no open at all.

use std::path::Path;

const SRC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../nonos-bootloader/src");

/// The GOP opens that set the mode the loader draws in: the firmware graphics
/// console holds GOP BY_DRIVER and would paint its text over the frames.
const KEPT: [&str; 3] =
    ["display/gop/change.rs", "display/gop/try_init.rs", "handoff/config/gop_handle/try_handle.rs"];

fn code(text: &str) -> String {
    text.lines()
        .filter(|l| {
            let t = l.trim_start();
            !(t.starts_with("//") || t.starts_with('*') || t.starts_with("/*"))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn walk(dir: &Path, found: &mut Vec<(String, String)>) {
    for entry in std::fs::read_dir(dir).expect("the loader source") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            walk(&path, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let rel =
                path.strip_prefix(SRC).expect("under the source").to_string_lossy().into_owned();
            found.push((rel, code(&std::fs::read_to_string(&path).expect("a source file"))));
        }
    }
}

fn sources() -> Vec<(String, String)> {
    let mut found = Vec::new();
    walk(Path::new(SRC), &mut found);
    found.sort();
    found
}

#[test]
fn only_the_gop_mode_code_opens_exclusive() {
    let opens: Vec<String> = sources()
        .into_iter()
        .filter(|(_, text)| text.contains("open_protocol_exclusive"))
        .map(|(rel, _)| rel)
        .collect();
    assert_eq!(opens, KEPT, "an exclusive open outside the GOP mode code");
    for (rel, text) in sources().into_iter().filter(|(rel, _)| KEPT.contains(&rel.as_str())) {
        assert!(!text.contains("open_protocol_exclusive::<Input>"), "{rel}");
        assert!(text.contains("open_protocol_exclusive::<GraphicsOutput>"), "{rel}");
    }
}

#[test]
fn keys_come_from_con_in_and_lines_go_to_con_out() {
    let all = sources();
    let read = |rel: &str| all.iter().find(|(r, _)| r == rel).map(|(_, t)| t.clone()).expect(rel);
    for rel in [
        "bootmenu/input.rs",
        "bootmenu/watch.rs",
        "display/boot/refusal/hold.rs",
        "menu/dev_check.rs",
        "setup/keys.rs",
    ] {
        assert!(read(rel).contains("crate::console_in::read_key()"), "{rel} reads keys elsewhere");
    }
    assert!(
        read("console_in.rs").contains("st.stdin().read_key()"),
        "keys are not read from ConIn"
    );
    for (rel, text) in &all {
        assert!(
            !text.contains("get_handle_for_protocol::<Input>"),
            "{rel} picks a text input handle of its own"
        );
    }
    let console = read("log/output/console.rs");
    assert!(console.contains("st.stdout().output_string(s)"), "global lines do not go to ConOut");
    assert!(
        !console.contains("locate_handle_buffer"),
        "global lines pick an output handle of their own"
    );
}
