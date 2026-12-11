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

//! The pinned keys are AMD chain: each ARK signs itself, its ASK and its
//! ASVK, and no generation ARK signs the keys of another.

use nsh_cvm::snp::PRODUCTS;
use nsh_cvm::x509::{parse, Key};

fn cn(cert: &[u8], name: &str) -> bool {
    cert.windows(name.len()).any(|w| w == name.as_bytes())
}

#[test]
fn each_ark_signs_itself_its_ask_and_its_asvk() {
    for p in PRODUCTS {
        let ark = parse(p.ark()).expect("ark parses");
        let ask = parse(p.ask()).expect("ask parses");
        let asvk = parse(p.asvk()).expect("asvk parses");
        assert!(ark.signed_by(&ark), "{p:?} ark");
        assert!(ask.signed_by(&ark), "{p:?} ask");
        assert!(asvk.signed_by(&ark), "{p:?} asvk");
        assert!(matches!(ark.key, Key::Rsa { n, .. } if n.len() == 512));
        let gen = format!("{p:?}");
        assert!(cn(ark.subject, &format!("ARK-{gen}")), "{p:?} ark name");
        assert!(cn(ask.subject, &format!("SEV-{gen}")), "{p:?} ask name");
        assert!(cn(asvk.subject, &format!("SEV-VLEK-{gen}")), "{p:?} asvk name");
    }
}

#[test]
fn no_ark_signs_another_generations_keys() {
    for a in PRODUCTS {
        for b in PRODUCTS.into_iter().filter(|&b| b != a) {
            let ark = parse(a.ark()).unwrap();
            assert!(!parse(b.ask()).unwrap().signed_by(&ark), "{a:?} over {b:?}");
            assert!(!parse(b.asvk()).unwrap().signed_by(&ark), "{a:?} over {b:?}");
        }
    }
}

#[test]
fn a_flipped_byte_in_a_pinned_key_breaks_its_signature() {
    for p in PRODUCTS {
        let ark = parse(p.ark()).unwrap();
        let mut ask = p.ask().to_vec();
        let at = ask.len() - 10;
        ask[at] ^= 1;
        let ask = parse(&ask).expect("still parses: the byte is in the signature");
        assert!(!ask.signed_by(&ark), "{p:?}");
    }
}

#[test]
fn both_pss_encodings_amd_uses_are_read_and_no_other() {
    use crate::snp_vectors::{MILAN_A_VCEK, MILAN_B_VCEK};
    use nsh_cvm::x509::{is_pss_sha384, PSS_SHA384};
    let long = parse(MILAN_A_VCEK).unwrap().alg;
    let short = parse(MILAN_B_VCEK).unwrap().alg;
    assert_eq!(long, PSS_SHA384);
    assert_eq!(short.len(), 67);
    assert!(is_pss_sha384(long) && is_pss_sha384(short));
    let mut salt32 = PSS_SHA384;
    salt32[66] = 0x20;
    assert!(!is_pss_sha384(&salt32));
    assert!(!is_pss_sha384(&short[..66]));
}
