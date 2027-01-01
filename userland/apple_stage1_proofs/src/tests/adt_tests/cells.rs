// NONOS Operating System (AGPL-3.0-or-later)
//! The cell counts a `reg` and its `ranges` are read with: two and two when
//! a node gives none, and a count that is not four bytes refused.

use super::*;

/// The AIC window of an M5 tree after `edit`.
fn aic(edit: impl Fn(&mut N)) -> Result<(u64, u64), AdtError> {
    let mut t = m5_tree();
    edit(&mut t);
    let blob = bytes(&t);
    Lineage::<8>::of(&Adt::new(&blob).unwrap(), "/arm-io/aic").unwrap().reg(0)
}

#[test]
fn a_cell_count_of_another_size_is_refused() {
    for name in ["#address-cells", "#size-cells"] {
        for value in [vec![], vec![2], vec![2, 0, 0], u64s(&[2])] {
            let on_bus = aic(|t| set(at(t, &["arm-io"]), name, value.clone()));
            assert_eq!(on_bus, Err(AdtError::BadValue), "{name} {value:?} of /arm-io");
        }
    }
    let on_root = aic(|t| set(t, "#address-cells", u64s(&[2])));
    assert_eq!(on_root, Err(AdtError::BadValue), "the parent side of ranges");
}

#[test]
fn an_m5_reads_as_it_did_with_its_counts_or_none() {
    let m5 = Ok((0x3_8100_0000, 0x1c_c000));
    assert_eq!(aic(|_| {}), m5);
    let none = |n: &mut N| n.props.retain(|p| !p.0.ends_with("-cells"));
    let bare = aic(|t| {
        none(t);
        none(at(t, &["arm-io"]));
    });
    assert_eq!(bare, m5, "two and two when absent");
}
