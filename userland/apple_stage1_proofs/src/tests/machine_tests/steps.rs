// NONOS Operating System (AGPL-3.0-or-later)
//! Each step of reading the machine failing once: every node it needs taken
//! out, and every value it needs left out, cut short or one byte too long,
//! refused by what is lacking; and what the stage can do without left out.

use super::*;
use MachineError::{BadCpus, NoAic, NoChip, NoPmgr, NoRam};

/// The M5 tree without the node at `path` below its root.
fn without(path: &[&str]) -> N {
    let mut t = m5_tree();
    let (last, above) = path.split_last().unwrap();
    let want = format!("{last}\0").into_bytes();
    let parent = at(&mut t, above);
    let before = parent.children.len();
    parent.children.retain(|c| c.props[0].1 != want);
    assert_eq!(parent.children.len() + 1, before, "{path:?} in the fixture");
    t
}

#[test]
fn a_tree_without_a_node_booting_needs_is_refused_by_it() {
    let cases: [(&[&str], MachineError); 5] = [
        (&["chosen"], NoRam),
        (&["arm-io"], NoChip),
        (&["arm-io", "aic"], NoAic),
        (&["arm-io", "pmgr"], NoPmgr),
        (&["cpus"], BadCpus),
    ];
    for (path, why) in cases {
        assert_eq!(read(&without(path)).err(), Some(why), "{path:?}");
    }
}

#[test]
fn a_value_missing_or_of_another_size_is_refused() {
    let bad = MachineError::Adt(AdtError::BadValue);
    let cases: [(&[&str], &str, MachineError); 6] = [
        (&["chosen"], "dram-base", NoRam),
        (&["chosen"], "dram-size", NoRam),
        (&["arm-io", "aic"], "aic-iack-offset", NoAic),
        (&["arm-io", "aic"], "reg", bad),
        (&["arm-io", "pmgr"], "reg", bad),
        (&["cpus", "cpu0"], "reg", BadCpus),
    ];
    for (path, name, why) in cases {
        let mut t = m5_tree();
        let value = at(&mut t, path).props.iter().find(|p| p.0 == name).unwrap().1.clone();
        // A `reg` may go on with more windows; the other values may not.
        let long = (!path.starts_with(&["arm-io"]) || name == "aic-iack-offset")
            .then(|| [&value[..], &[0]].concat());
        let first = if name == "reg" && path[0] == "arm-io" { 15 } else { value.len() - 1 };
        for v in [Some(vec![]), Some(value[..first].to_vec()), long].into_iter().flatten() {
            let mut t = m5_tree();
            set(at(&mut t, path), name, v.clone());
            assert_eq!(read(&t).err(), Some(why), "{path:?} {name} of {} bytes", v.len());
        }
    }
    let mut t = m5_tree();
    set(at(&mut t, &["cpus", "cpu0"]), "cpu-impl-reg", vec![0; 7]);
    assert_eq!(read(&t).err(), Some(BadCpus), "cpu-impl-reg of 7 bytes");
    for len in [1, 23, 25, 47] {
        let mut t = m5_tree();
        set(at(&mut t, &["arm-io"]), "ranges", vec![0; len]);
        assert_eq!(read(&t).err(), Some(bad), "ranges of {len} bytes");
    }
}

#[test]
fn what_the_stage_can_do_without_is_left_out() {
    let m = read(&without(&["arm-io", "uart0"])).expect("no UART");
    assert_eq!((m.uart, m.wdt, m.smc, m.mtp), (None, None, None, None));
    let mut t = m5_tree();
    set(at(&mut t, &["arm-io", "uart0"]), "reg", vec![0; 15]);
    assert_eq!(read(&t).expect("a UART read wrongly").uart, None);
    assert_eq!(read(&m5_tree()).unwrap().darts.unwrap().count, 0);
}
