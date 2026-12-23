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

//! Every store write a keep makes, cut with the disk's write cache having put
//! down any part of what it took since the last flush. A keep, a
//! replacement, a removal and a withdrawal each leave the store as it was
//! or as it will be. Only the descriptor a removal drops may read as damage,
//! as when the cut comes with no cache (tests_remove.rs).

use std::collections::BTreeSet;

use super::blk::store_remove::remove;
use super::blk::store_withdraw::withdraw;
use super::blk::store_write::append;
use super::fixture::{bytes, image, install, refs, three, without, Layout};
use super::landing::every_landing;
use super::run::{digests, load_counting};

fn with(files: &[(String, Vec<u8>)], name: &str, data: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut out = files.to_vec();
    out.push((String::from(name), data.to_vec()));
    out
}

#[test]
fn an_append_landing_any_part_of_the_cache_leaves_the_old_store_or_the_new() {
    for layout in [Layout::Installer, Layout::Packer] {
        for len in [1usize, 700, 20_000] {
            let files = three();
            install(&image(&refs(&files), layout));
            let data = bytes(5, len);
            let (old, new) = (digests(&files), digests(&with(&files, "/nonos/new", &data)));
            every_landing(&|| _ = append("/nonos/new", &data), &|g, landed, got| {
                let (got, refused) = got.expect("the store still loads");
                let at = format!("{layout:?} {len} bytes, group {g} {landed:?}");
                assert_eq!(refused, 0, "{at}: an entry left out as damaged");
                assert!(got == old || got == new, "{at}: {got:?}");
            });
        }
    }
}

/*
 * The fourth file of a packed store grows the table over the first payload,
 * which moves out of its way first: the move, the repoint and the grown
 * table each sit behind a flush.
 */
#[test]
fn an_append_that_moves_a_payload_out_of_the_table_lands_whole_or_not() {
    let files: Vec<_> = (0..3).map(|i| (format!("/kept/{i}"), bytes(i, 900))).collect();
    install(&image(&refs(&files), Layout::Packer));
    let data = bytes(9, 600);
    let (old, new) = (digests(&files), digests(&with(&files, "/kept/3", &data)));
    every_landing(&|| _ = append("/kept/3", &data), &|g, landed, got| {
        let (got, refused) = got.expect("the store still loads");
        assert_eq!(refused, 0, "group {g} {landed:?}");
        assert!(got == old || got == new, "group {g} {landed:?}: {got:?}");
    });
}

#[test]
fn a_replacement_landing_any_part_of_the_cache_serves_the_old_bytes_or_the_new() {
    for layout in [Layout::Installer, Layout::Packer] {
        let mut files = three();
        files[0] = (String::from("/nonos/wallet/vault"), bytes(1, 3000));
        install(&image(&refs(&files), layout));
        let fresh = bytes(77, 3000);
        let mut renewed = files.clone();
        renewed[0].1 = fresh.clone();
        let (old, new) = (digests(&files), digests(&renewed));
        every_landing(&|| _ = append("/nonos/wallet/vault", &fresh), &|g, landed, got| {
            let (got, refused) = got.expect("the store still loads");
            assert_eq!(refused, 0, "{layout:?} group {g} {landed:?}");
            assert!(got == old || got == new, "{layout:?} group {g} {landed:?}: {got:?}");
        });
    }
}

#[test]
fn a_removal_landing_any_part_of_the_cache_keeps_every_other_file() {
    for n in [1usize, 4, 5, 9] {
        let all: Vec<_> =
            (0..n).map(|i| (format!("/kept/{i}"), bytes(i as u8, 100 + i * 211))).collect();
        for k in [0, n / 2, n - 1] {
            install(&image(&refs(&all), Layout::Installer));
            let gone = all[k].0.clone();
            let old: BTreeSet<_> = digests(&all).into_iter().collect();
            let rest: BTreeSet<_> = digests(&without(&all, k)).into_iter().collect();
            every_landing(&|| _ = remove(&gone), &|g, landed, got| {
                let (got, refused) = got.expect("the store still loads");
                let got: BTreeSet<_> = got.into_iter().collect();
                let at = format!("{n} files, removing {k}, group {g} {landed:?}");
                let sound = match refused {
                    0 => got == old || got == rest,
                    1 => got == rest,
                    _ => false,
                };
                assert!(sound, "{at}: {refused} left out, found {got:?}");
            });
            let (got, refused) = load_counting().expect("loads");
            assert_eq!((digests(&got).into_iter().collect(), refused), (rest, 0));
        }
    }
}

#[test]
fn a_withdrawal_landing_any_part_of_the_cache_leaves_the_record_or_nothing_of_it() {
    let mut files = three();
    files[0] = (String::from("/nonos/wallet/vault"), bytes(1, 3000));
    install(&image(&refs(&files), Layout::Packer));
    let (old, gone) = (digests(&files), digests(&without(&files, 0)));
    every_landing(&|| _ = withdraw("/nonos/wallet/vault", &[0u8; 3000]), &|g, landed, got| {
        let (got, _) = got.expect("the store still loads");
        assert!(got == old || got == gone, "group {g} {landed:?}: {got:?}");
    });
}
