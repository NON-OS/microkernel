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
//! Looks at the machine become records: the first look starts what is
//! running, later looks start what appeared and end what went, the ticks
//! between two looks are the load, and the tail new refusal and box lines
//! are recorded with the name of the capsule from the table.

mod common;

use city_sense::Sense;
use common::table;
use nonos_eventlog::{Event, LogHeader, LogReader, LogWriter};

fn log() -> LogWriter {
    LogWriter::new(LogHeader { log_id: [1; 16], start_ms: 0 })
}

fn events(w: &LogWriter) -> Vec<String> {
    LogReader::new(w.bytes())
        .unwrap()
        .map(|r| format!("{:?}", r.unwrap().event().unwrap()))
        .collect()
}

fn registry(pid: u32, m: u8) -> Vec<u8> {
    let mut e = pid.to_be_bytes().to_vec();
    e.extend([m; 32]);
    e.extend(0x8000_1819u64.to_be_bytes());
    e.push(255);
    e
}

#[test]
fn processes_start_end_and_load_the_machine() {
    let (mut w, mut s) = (log(), Sense::new());
    s.look(
        &mut w,
        10,
        &table(1000, 400, &[(1, 2, "init", 1), (9, 3, "wm", 2)]),
        &registry(9, 7),
        None,
    )
    .unwrap();
    s.look(
        &mut w,
        20,
        &table(1100, 425, &[(9, 3, "wm", 2), (12, 1, "city", 3), (13, 5, "gone", 4)]),
        &[],
        None,
    )
    .unwrap();
    let got = events(&w);
    assert!(got[0].contains("pid: 1,") && got[0].starts_with("CapsuleStart"));
    assert!(
        got[1].contains("pid: 9, caps: 2147489817, measurement: [7,"),
        "attested caps and measurement: {}",
        got[1]
    );
    assert!(got[2].starts_with("CapsuleStart") && got[2].contains("pid: 12,"));
    assert!(got[3].starts_with("CapsuleExit(CapsuleExit { pid: 1, code: -1 })"));
    assert_eq!(
        got[4],
        "ComputeLoad(ComputeLoad { busy_permille: 125, processes: 2, mem_kb: 600 })"
    );
    assert_eq!(got.len(), 5, "a zombie is not started: {got:#?}");
}

/// The CPUs are read one after another, so a sample can hold a few ticks
/// more than the clock of the boot CPU passed.
#[test]
fn a_load_never_passes_the_whole_machine() {
    let (mut w, mut s) = (log(), Sense::new());
    let one = [(1, 2, "init", 1)];
    s.look(&mut w, 10, &table(1000, 400, &one), &[], None).unwrap();
    s.look(&mut w, 20, &table(1100, 603, &one), &[], None).unwrap();
    let last = events(&w).pop().unwrap();
    assert!(last.contains("busy_permille: 1000,"), "{last}");
}

#[test]
fn the_tails_new_lines_are_refusals_and_box_runs() {
    let (mut w, mut s) = (log(), Sense::new());
    let t = table(1, 0, &[(41, 2, "hello", 1)]);
    let mut tail = b"[CAP-DENY] pid=3 syscall=MkLogTail(1196379981)\n".to_vec();
    s.look(&mut w, 1, &t, &[], Some(&tail)).unwrap();
    tail.extend_from_slice(b"[CAP-DENY] pid=41 syscall=MkLogTail(1196379981)\n");
    tail.extend_from_slice(b"[CAP-KILL] pid=41 capsule=hello syscall=MkLogTail(0x474f4c4d) allowlist=manifest:0x1819\n");
    let policy = "ab".repeat(32);
    let line = format!("[BOX] v=1 preset=strict policy={policy} refused=3 write=1 network=2 exec=0 jit=0 display=0 models=0 call=0 barred=0 unserved=0 started=yes exit=0 source=capsule_linux\n");
    tail.extend_from_slice(line.as_bytes());
    let found = s.look(&mut w, 2, &t, &[], Some(&tail)).unwrap();
    assert_eq!((found.refusals, found.boxes), (2, 1));
    let got = events(&w);
    assert!(
        got[1].contains("pid: 41, syscall: 1196379981, killed: false, capsule: \"hello\""),
        "{}",
        got[1]
    );
    assert!(got[2].contains("killed: true, capsule: \"hello\""));
    assert!(got[3].starts_with("BoxRun(BoxRun { started: true, exit: 0, refused: [1, 2, 0,"));
    assert!(!got.iter().any(|e| e.contains("pid: 3,")), "the first look's lines are not misdated");
    assert!(matches!(
        LogReader::new(w.bytes()).unwrap().last().unwrap().unwrap().event().unwrap(),
        Event::BoxRun(_)
    ));
}

#[test]
fn a_line_for_the_city_that_does_not_read_is_counted_and_named() {
    let (mut w, mut s) = (log(), Sense::new());
    let t = table(1, 0, &[(41, 2, "hello", 1)]);
    let mut tail = b"[CAP-DENY] pid=3 syscall=MkLogTail(1196379981)\n".to_vec();
    s.look(&mut w, 1, &t, &[], Some(&tail)).unwrap();
    tail.extend_from_slice(b"[CAP-DENY] pid=forty syscall=MkLogTail(1)\n");
    tail.extend_from_slice(b"[CAP-KILL] \xFF pid=41\n");
    tail.extend_from_slice(b"\xFF an unrelated line\n");
    let found = s.look(&mut w, 2, &t, &[], Some(&tail)).unwrap();
    assert_eq!(
        (found.refusals, found.unread),
        (0, 2),
        "two of ours did not read; one was not ours"
    );
    assert_eq!(found.why, Some("a kernel line for the city that is not UTF-8"));
    let odd = s.look(&mut w, 3, &[1, 2, 3], &[], None).unwrap();
    assert_eq!(odd.why, Some("a process table this reader does not know"));
}

/// The busy shares of the loads `w` holds, in order.
fn loads(w: &LogWriter) -> Vec<u16> {
    LogReader::new(w.bytes())
        .unwrap()
        .filter_map(|r| match r.unwrap().event().unwrap() {
            Event::ComputeLoad(l) => Some(l.busy_permille),
            _ => None,
        })
        .collect()
}

#[test]
fn a_load_is_written_when_the_city_can_show_it_changed() {
    let (mut w, mut s) = (log(), Sense::new());
    let one = [(7, 1, "shell", 0)];
    // Each look a thousand ticks on, busy for `share` permille of both CPUs.
    let (mut total, mut busy) = (1000, 0);
    let mut look = |s: &mut Sense, w: &mut LogWriter, t: u64, share: u64| {
        total += 1000;
        busy += 2 * share;
        s.look(w, t, &table(total, busy, &one), &[], None).unwrap();
    };
    look(&mut s, &mut w, 0, 0);
    for (t, share) in
        [120, 130, 110, 140, 160, 150, 890, 905, 910, 940, 951, 951].iter().enumerate()
    {
        look(&mut s, &mut w, t as u64 + 1, *share);
    }
    // 130, 110 and 140 sit within a step of 120; 160 is past it, 150 is not;
    // from 900 every change is kept, so 951 is written once and the brownout
    // is crossed at the look that crossed it.
    assert_eq!(loads(&w), [120, 160, 890, 905, 910, 940, 951]);
}
