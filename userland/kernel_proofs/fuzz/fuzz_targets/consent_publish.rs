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

//! Any bytes as what a capsule hands the workbench consent calls: the app
//! name of an ask, through app_named of src/security/workbench/ask/publish.rs,
//! and the record and receipt of QUOTE_PUBLISH, through before_copy and
//! after_copy of src/security/local_build/publish_rule.rs, as they ship.
//!
//! A name is kept only when it is 1 to MAX_APP printable bytes with no quote
//! and no backslash, and then byte for byte. A receipt is quoted only when
//! its lengths and caps pass, it is exactly the receipt of a build of its
//! own values and the trailer given, its program folds and was admitted, and
//! then with the head of its own chain; the fold and the table are asked
//! about its program and caps alone, the table only after the fold. The
//! receipt is a well-formed one with byte edits, or the raw bytes.

#![no_main]

use kernel_proofs::security::local_build_rules::publish_rule::{
    after_copy, before_copy, PublishRefusal, RECEIPT_MAX, TRAILER_MAX,
};
use kernel_proofs::security::local_build_rules::rules::LOCAL_CEILING;
use libfuzzer_sys::fuzz_target;
use nonos_receipt::{build_shape, BuildValues, Chain, Receipt};

#[path = "../../../../src/security/workbench/ask/publish.rs"]
mod publish;

use publish::{app_named, MAX_APP};

/// The first 32 bytes of `at`, zero past its end.
fn take32(at: &[u8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    let n = at.len().min(32);
    out[..n].copy_from_slice(&at[..n]);
    out
}

fn name(raw: &[u8]) {
    let mut out = [0u8; MAX_APP];
    let plain = |b: &u8| (b' '..=b'~').contains(b) && *b != b'"' && *b != b'\\';
    let want = !raw.is_empty() && raw.len() <= MAX_APP && raw.iter().all(plain);
    match app_named(raw, &mut out) {
        Some(n) => {
            assert!(want, "a name kept that the strip cannot show verbatim");
            assert_eq!(&out[..n], raw);
        }
        None => assert!(!want, "a name refused that the strip shows verbatim"),
    }
    // An answer binds only to the very digest and nonce it was asked with.
    let (d, e) = (take32(raw), take32(raw.get(7..).unwrap_or(&[])));
    let (n1, n2) = ([raw.len() as u8; 16], [raw.first().copied().unwrap_or(0); 16]);
    assert_eq!(publish::binds(&d, &n1, &e, &n2), d == e && n1 == n2);
    assert_eq!(publish::digest_prefix(&d).to_be_bytes(), d[..8]);
}

fn quote(data: &[u8]) {
    if data.len() < 1 + 4 * 32 + 8 + 4 {
        return;
    }
    let mode = data[0];
    let (elf, tree, recipe) = (take32(&data[1..]), take32(&data[33..]), take32(&data[65..]));
    let trailer_digest = take32(&data[97..]);
    let caps = u64::from_le_bytes(data[129..137].try_into().unwrap());
    let trailer_len = usize::from(u16::from_le_bytes([data[137], data[138]]));
    let fold_ok = mode & 2 != 0;
    let admitted_ok = mode & 4 != 0;
    let rest = &data[141..];

    let receipt: Vec<u8> = if mode & 1 == 0 {
        let v =
            BuildValues { elf_digest: elf, tree_hash: tree, recipe_digest: recipe, trailer_digest };
        let mut r = build_shape(&v).encode().expect("a build receipt encodes");
        for e in rest.chunks_exact(3) {
            if r.is_empty() {
                break;
            }
            let at = usize::from(u16::from_le_bytes([e[0], e[1]])) % r.len();
            r[at] = e[2];
        }
        r
    } else {
        rest.to_vec()
    };

    let size_ok =
        (1..=RECEIPT_MAX).contains(&receipt.len()) && (1..=TRAILER_MAX).contains(&trailer_len);
    let before = before_copy(receipt.len(), trailer_len, caps, LOCAL_CEILING);
    let want_before = if !size_ok {
        Err(PublishRefusal::Size)
    } else if caps & !LOCAL_CEILING != 0 {
        Err(PublishRefusal::Ceiling)
    } else {
        Ok(())
    };
    assert_eq!(before, want_before);

    let mut asked_fold = None;
    let mut asked_table = None;
    let got = after_copy(
        &receipt,
        trailer_digest,
        caps,
        |d, c| {
            asked_fold = Some((*d, c));
            fold_ok
        },
        |d, c| {
            asked_table = Some((*d, c));
            admitted_ok
        },
    );
    let decoded = Receipt::decode(&receipt).ok();
    if let Some((d, c)) = asked_fold {
        let r = decoded.as_ref().expect("the fold is asked only of a receipt that decodes");
        assert_eq!((d, c), (r.build.elf_digest, caps), "the fold asked of another program");
    }
    if let Some(asked) = asked_table {
        assert_eq!(Some(asked), asked_fold, "the table asked before the fold, or of another");
        assert!(fold_ok, "the table asked after a fold that failed");
    }
    match got {
        Ok(head) => {
            let r = decoded.expect("a quoted receipt decodes");
            assert!(r.quote.document.is_empty());
            let own = BuildValues {
                elf_digest: r.build.elf_digest,
                tree_hash: r.build.tree_hash,
                recipe_digest: r.build.recipe_digest,
                trailer_digest,
            };
            let shape = build_shape(&own).encode().expect("encodes");
            assert_eq!(
                shape, receipt,
                "a receipt quoted that is not the build receipt of its values"
            );
            assert!(fold_ok && admitted_ok);
            assert_eq!(head, Chain::decode(&receipt).expect("its chain decodes").head());
        }
        Err(PublishRefusal::Fold) => assert!(!fold_ok && asked_table.is_none()),
        Err(PublishRefusal::NotAdmitted) => assert!(fold_ok && !admitted_ok),
        Err(PublishRefusal::Frame) | Err(PublishRefusal::Shape) => assert!(asked_fold.is_none()),
        Err(r) => panic!("after_copy answered {r:?}, a refusal of before_copy"),
    }
    // The receipt of a build, unedited, of a program that folds and was
    // admitted, is quoted.
    if mode & 1 == 0 && rest.len() < 3 && fold_ok && admitted_ok {
        assert!(got.is_ok(), "a build receipt refused: {got:?}");
    }
}

fuzz_target!(|data: &[u8]| {
    match data.split_first() {
        Some((0, raw)) => name(raw),
        Some((_, rest)) => quote(rest),
        None => {}
    }
});
