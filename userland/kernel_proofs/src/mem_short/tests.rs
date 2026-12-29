// NONOS Operating System (AGPL-3.0-or-later)
use super::short_rule::{largest, mib};

#[test]
fn the_largest_holders_come_first_and_ties_go_by_pid() {
    let owners = [(5, 10 << 20), (3, 300 << 20), (0, 900 << 20), (9, 0), (4, 300 << 20), (7, 1)];
    assert_eq!(largest(&owners, 3), vec![(3, 300 << 20), (4, 300 << 20), (5, 10 << 20)]);
    assert_eq!(largest(&owners, 10).len(), 4, "no kernel entry, no holder of nothing");
}

#[test]
fn a_holder_of_a_page_reads_as_a_whole_mib() {
    assert_eq!((mib(0), mib(1), mib(1 << 20), mib((1 << 20) + 1)), (0, 1, 1, 2));
}
