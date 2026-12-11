// NONOS Operating System (AGPL-3.0-or-later)
//! The cpu and bench lines: what the writer prints, the parser takes back;
//! of every single-byte change to the written lines only a hex digit put for
//! a digit can stand; one cpu line per report; and a benchmark outside the
//! fixed set is refused to its caller, never written.

use nonos_hwreport::bench::{Bench, KINDS};
use nonos_hwreport::cpu::Cpu;
use nonos_hwreport::parse::{check, Fault};
use nonos_hwreport::report::Report;

const CPU: Cpu = Cpu {
    vendor: *b"GenuineIntel",
    signature: 0x000906ea,
    leaf1: [0x7ffafbbf, 0xbfebfbff],
    leaf7: [0x029c67af, 0x40000000, 0xbc000400],
    ext1: [0x00000121, 0x2c100800],
};

fn report(cpus: usize, benches: &[Bench]) -> Vec<u8> {
    let mut buf = vec![0u8; 4096];
    let mut r = Report::new(&mut buf, b"97f4ed777", b"standard", false);
    for _ in 0..cpus {
        r.cpu(&CPU);
    }
    for b in benches {
        assert!(r.bench(b), "{b:?}");
    }
    let (n, _) = r.finish();
    buf.truncate(n);
    buf
}

#[test]
fn written_lines_parse_back() {
    let all: Vec<Bench> =
        (0..KINDS.len()).map(|k| Bench { kind: k, value: 1000 + k as u64, runs: 5 }).collect();
    let text = report(1, &all);
    let s = check(&text).expect("a written report parses");
    assert_eq!((s.cpu, s.bench), (1, KINDS.len() as u32));
    let shown = String::from_utf8_lossy(&text);
    assert!(
        shown.contains("cpu 47656e75696e65496e74656c 000906ea l1=7ffafbbf.bfebfbff"),
        "{shown}"
    );
    assert!(shown.contains("bench mem-read 1000 MB/s 5\n"), "{shown}");
    assert!(shown.contains("bench tide-wave 1000 tok/s 5\n"), "{shown}");
}

#[test]
fn a_second_cpu_line_is_refused() {
    assert!(matches!(check(&report(2, &[])), Err(Fault::Field(_))));
}

#[test]
fn an_unknown_bench_is_refused_to_its_caller() {
    let mut buf = vec![0u8; 512];
    let mut r = Report::new(&mut buf, b"c", b"p", false);
    assert!(!r.bench(&Bench { kind: KINDS.len(), value: 9, runs: 1 }));
    let (n, cut) = r.finish();
    assert!(!cut);
    let s = check(&buf[..n]).expect("parses");
    assert_eq!(s.bench, 0);
}

#[test]
fn every_byte_change_of_the_new_lines() {
    let text = report(1, &[Bench { kind: 2, value: 3120, runs: 8 }]);
    let start = text.windows(4).position(|w| w == b"cpu ").expect("cpu line");
    let end = text.windows(4).position(|w| w == b"end ").expect("end line");
    let mut refused = 0;
    for at in start..end {
        for v in 0u8..=255 {
            if v == text[at] || v == b'\n' {
                continue;
            }
            let mut t = text.clone();
            t[at] = v;
            // Every change is judged without a panic; one to a hex digit
            // can stand, any other byte in a field cannot.
            let digit = v.is_ascii_digit() || (b'a'..=b'f').contains(&v);
            match check(&t) {
                Err(_) => refused += 1,
                Ok(_) => assert!(digit && text[at] != b' ', "byte {at} to {v:#x} stood"),
            }
        }
    }
    assert!(refused > 0);
}

#[test]
fn bench_fields_by_rule() {
    for (line, good) in [
        ("bench mem-read 0 MB/s 1", true),
        ("bench mem-read 01 MB/s 1", false),
        ("bench mem-read 5 tok/s 1", false),
        ("bench mem-read 5 MB/s 0", false),
        ("bench mem-write 5 MB/s 1", false),
        ("bench nvme-seq-read 5 MB/s 4294967295", true),
        ("bench nvme-seq-read 5 MB/s 4294967296", false),
    ] {
        let text = format!("NONOS-HWREPORT 1\nbuild c p\nposture confined\n{line}\nend 4\n");
        assert_eq!(check(text.as_bytes()).is_ok(), good, "{line}");
    }
}
