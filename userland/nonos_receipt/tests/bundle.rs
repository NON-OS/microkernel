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
//! A proof bundle: the receipt and its attachments read back whole, the
//! chain the same as the receipt alone, and each refusal of §5.

mod common;

use nonos_receipt::*;

fn file(path: &str, bytes: &[u8]) -> File {
    File { path: path.into(), bytes: bytes.to_vec() }
}

fn bundle() -> Bundle {
    let attachments = Attachments {
        elf: Some(b"\x7fELF".to_vec()),
        trailer: Some(vec![9; 40]),
        source: Some(vec![file("src/a.rs", b"fn a() {}"), file("src/b.rs", b"")]),
        test_files: vec![file("tests/b.rs", b"#[test] fn b() {}"), file("tests/a.rs", b"x")],
        inferences: vec![vec![1; 10], vec![2; 10]],
        events: Some(vec![3; 30]),
        proofs: Some(vec![file("formal/A.lean", b"theorem a : True := trivial")]),
    };
    Bundle { receipt: common::receipt(), attachments }
}

#[test]
fn a_bundle_reads_back_whole_with_the_receipts_own_chain() {
    let b = bundle().encode().unwrap();
    let (got, chain) = Bundle::decode(&b).unwrap();
    assert_eq!(got, bundle());
    assert_eq!(chain, Chain::decode(&common::bytes()).unwrap(), "attachments are not chained");
    assert_eq!(Receipt::decode(&b), Err(Error::Trailing), "a bundle is not a bare receipt");
    let bare = Bundle { attachments: Attachments::default(), ..bundle() };
    assert_eq!(bare.encode().unwrap(), common::bytes());
}

#[test]
fn attachments_may_come_in_any_order() {
    let r = common::bytes();
    let elf = [&attachment_head(Kind::Elf, 2).unwrap()[..], b"EL"].concat();
    let ev = [&attachment_head(Kind::Events, 1).unwrap()[..], b"E"].concat();
    let (got, _) = Bundle::decode(&[&r[..], &ev, &elf].concat()).unwrap();
    assert_eq!(
        (got.attachments.elf, got.attachments.events),
        (Some(b"EL".to_vec()), Some(b"E".to_vec()))
    );
}

#[test]
fn each_once_only_kind_is_refused_twice_and_the_others_are_not() {
    for kind in KINDS {
        let one = [&attachment_head(kind, 0).unwrap()[..]].concat();
        let one = if kind == Kind::TestFile {
            [&attachment_head(kind, 3).unwrap()[..], &[1, 0, b'a']].concat()
        } else {
            one
        };
        let mut two = one.clone();
        if kind == Kind::TestFile {
            two.extend_from_slice(
                &[&attachment_head(kind, 3).unwrap()[..], &[1, 0, b'b']].concat(),
            );
        } else {
            two.extend_from_slice(&one);
        }
        let got = Bundle::decode(&[&common::bytes()[..], &two].concat());
        match kind.once() {
            true => {
                assert_eq!(got.err(), Some(Error::AttachmentRepeated(kind.number())), "{kind:?}")
            }
            false => assert!(got.is_ok(), "{kind:?}: {got:?}"),
        }
    }
    assert_eq!(KINDS.iter().filter(|k| !k.once()).count(), 2);
}

#[test]
fn an_unknown_kind_a_reserved_byte_or_a_short_body_is_refused() {
    let r = common::bytes();
    let mut head = attachment_head(Kind::Elf, 4).unwrap();
    head[0] = 8;
    assert_eq!(
        Bundle::decode(&[&r[..], &head, b"abcd"].concat()).err(),
        Some(Error::AttachmentKind(8))
    );
    let mut head = attachment_head(Kind::Elf, 4).unwrap();
    head[2] = 1;
    assert_eq!(
        Bundle::decode(&[&r[..], &head, b"abcd"].concat()).err(),
        Some(Error::Reserved(Place::Attachment(1)))
    );
    let head = attachment_head(Kind::Elf, 4).unwrap();
    let short = Bundle::decode(&[&r[..], &head, b"abc"].concat()).err();
    assert_eq!(short, Some(Error::CutShort { at: Place::Attachment(1), field: "body" }));
    let half = Bundle::decode(&[&r[..], &head[..5]].concat()).err();
    assert_eq!(half, Some(Error::CutShort { at: Place::Attachments, field: "attachment_head" }));
}

#[test]
fn files_must_come_in_path_byte_order_and_test_paths_once() {
    let mut b = bundle();
    b.attachments.source = Some(vec![file("src/b.rs", b""), file("src/a.rs", b"")]);
    assert_eq!(b.encode(), Err(Error::PathOrder { kind: 3 }));
    let mut b = bundle();
    b.attachments.proofs = Some(vec![file("A.lean", b""), file("A.lean", b"")]);
    assert_eq!(b.encode(), Err(Error::PathOrder { kind: 7 }));
    let mut b = bundle();
    b.attachments.test_files.push(file("tests/a.rs", b"again"));
    assert_eq!(b.encode(), Err(Error::PathOrder { kind: 4 }));
    // The reader holds the same order, written by hand.
    let body = [&[1u8, 0, b'b', 0, 0, 0, 0][..], &[1, 0, b'a', 0, 0, 0, 0]].concat();
    let bytes =
        [&common::bytes()[..], &attachment_head(Kind::Source, body.len()).unwrap(), &body].concat();
    assert_eq!(Bundle::decode(&bytes).err(), Some(Error::PathOrder { kind: 3 }));
    let cut =
        [&common::bytes()[..], &attachment_head(Kind::Source, 5).unwrap(), &[1, 0, b'a', 9, 0]]
            .concat();
    assert!(matches!(
        Bundle::decode(&cut).err(),
        Some(Error::CutShort { at: Place::Attachment(3), .. })
    ));
}
