// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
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

//! The USB-C and screen brightness lines in plain words (typec/words.rs,
//! backlight/words.rs): each says what the controller, port or screen is
//! doing, names a firmware method only beside what it is for, and leans
//! on no controller's own acronym alone.

#[path = "../../capsule_acpi/src/backlight/words.rs"]
mod backlight;
#[path = "../../capsule_acpi/src/typec/words.rs"]
mod typec;

fn text(b: &[u8]) -> &str {
    core::str::from_utf8(b).unwrap()
}

const USBC: [&[u8]; 9] = [
    typec::RUNNING,
    typec::STUCK,
    typec::RETRY,
    typec::FAILED,
    typec::STORM,
    typec::NO_CRS,
    typec::NO_WINDOW,
    typec::NO_DSM,
    typec::NO_ANSWER,
];

#[test]
fn every_usb_c_state_has_its_own_words_and_names_no_ppm() {
    for (i, a) in USBC.iter().enumerate() {
        assert!(USBC[i + 1..].iter().all(|b| b != a), "{}", text(a));
        assert!(!text(a).contains("PPM") && !text(a).contains("Type-C"), "{}", text(a));
    }
    for line in [typec::STUCK, typec::RETRY, typec::NO_CRS, typec::NO_DSM, typec::NO_ANSWER] {
        assert!(text(line).contains("USB-C controller"), "{}", text(line));
    }
    assert!(text(typec::PREFIX).starts_with("USB-C (UCSI)"));
}

#[test]
fn a_port_says_whether_nonos_gives_or_takes_power() {
    assert!(text(typec::GIVING).contains("giving it power"));
    assert!(text(typec::TAKING).contains("taking power from it"));
    assert!(text(typec::NOTHING).ends_with("nothing attached"));
    for w in [typec::GIVING, typec::TAKING, typec::NOTHING, typec::UNKNOWN] {
        assert!(!text(w).contains("sourcing") && !text(w).contains("sinking"), "{}", text(w));
    }
}

#[test]
fn a_firmware_method_is_named_beside_what_it_is_for() {
    assert!(text(typec::NO_CRS).contains("no address") && text(typec::NO_CRS).contains("(_CRS)"));
    assert!(text(typec::NO_DSM).contains("way to talk") && text(typec::NO_DSM).contains("(_DSM)"));
    assert!(text(backlight::NO_LEVELS).contains("brightness levels (_BCL)"));
    assert!(text(backlight::REFUSED).contains("refused the new level (_BCM)"));
}

#[test]
fn the_screen_brightness_lines_read_as_sentences() {
    assert!(text(backlight::BACKLIGHT).starts_with("screen brightness"));
    assert!(text(backlight::LEVELS).contains("brightness levels, now at level"));
    assert!(text(backlight::NOW_UNKNOWN).contains("the current one not read"));
    assert!(text(backlight::ASKED).starts_with("% asked"));
}

#[test]
fn a_brightness_left_unchanged_says_why_and_what_stays() {
    assert!(text(backlight::REFUSED).ends_with("the screen stays as bright as it was"));
    let driven = text(backlight::DRIVEN);
    assert!(driven.starts_with("screen brightness: a display driver") && driven.contains("(_BCM)"));
    assert!(driven.ends_with("nothing is changed here"), "{driven}");
    assert!(text(backlight::NOTICE).ends_with("display notice ("));
    assert!(text(backlight::NOTICE_END).ends_with("nothing is done here"));
    for w in [backlight::REFUSED, backlight::DRIVEN, backlight::NOTICE, backlight::NOTICE_END] {
        assert!(w.len() < 200 && !text(w).contains("engine"), "{}", text(w));
    }
}

#[test]
fn a_charger_line_reads_as_one_sentence_part_after_part() {
    let line = [
        typec::PORT,
        b"1",
        typec::TAKING,
        typec::CHARGER,
        typec::OFFERED,
        b"65000",
        typec::USING,
        b"45000",
        b" mW",
    ]
    .concat();
    let said = "USB-C port 1: attached, N\u{d8}NOS taking power from it, a charger, \
                offered up to 65000 mW, using 45000 mW";
    assert_eq!(text(&line), said);
    assert!(text(&[b"2", typec::PORTS_FOUND].concat()).starts_with("2 ports found"));
}
