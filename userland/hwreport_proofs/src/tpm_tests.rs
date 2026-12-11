// NONOS Operating System (AGPL-3.0-or-later)
//! The tpm line: written from the words of MkTpmVendor and read back, at most
//! once a report, and every field held to its width.

use nonos_hwreport::parse::check;
use nonos_hwreport::report::Report;
use nonos_hwreport::tpm::Tpm;

/// The answer of an Infineon part, as the eight words come.
const WORDS: [u32; 8] = [0x4946_5800, 0x534c_4239, 0x3637_3200, 0, 0, 0, 0x0007_0055, 0x0011_cb00];

fn report(tpms: usize) -> Vec<u8> {
    let mut buf = vec![0u8; 4096];
    let mut r = Report::new(&mut buf, b"55c568403", b"standard", false);
    for _ in 0..tpms {
        r.tpm(&Tpm::from_words(WORDS));
    }
    let (n, _) = r.finish();
    buf.truncate(n);
    buf
}

#[test]
fn the_written_line_reads_back_in_the_order_the_words_came() {
    let text = report(1);
    let line = text.split(|b| *b == b'\n').find(|l| l.starts_with(b"tpm ")).expect("a tpm line");
    assert_eq!(line, b"tpm 49465800 v=534c4239.36373200.00000000.00000000 type=00000000 fw=00070055.0011cb00");
    assert_eq!(check(&text).expect("the report parses").tpm, 1);
}

#[test]
fn a_second_tpm_line_is_refused() {
    assert!(check(&report(2)).is_err());
}

#[test]
fn every_field_at_every_wrong_width_or_tag_is_refused() {
    let good = "tpm 49465800 v=534c4239.36373200.00000000.00000000 type=00000000 fw=00070055.0011cb00";
    let bad = [
        good.replace("49465800", "4946580"),
        good.replace("49465800", "494658000"),
        good.replace("49465800", "4946580g"),
        good.replace("v=", "w="),
        good.replace(".00000000 type", " type"),
        good.replace("type=00000000", "type=00000000.00000000"),
        good.replace("fw=00070055.0011cb00", "fw=00070055"),
        good.replace("fw=", "firmware="),
        format!("{good} extra"),
        good.replace(' ', "  "),
    ];
    let head = String::from_utf8(report(0)).unwrap();
    let (body, _) = head.split_once("end ").unwrap();
    for line in bad {
        let text = format!("{body}{line}\nend 4\n");
        assert!(check(text.as_bytes()).is_err(), "{line}");
    }
    let text = format!("{body}{good}\nend 4\n");
    assert!(check(text.as_bytes()).is_ok(), "the good line in the same frame");
}
