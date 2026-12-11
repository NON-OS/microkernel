// NONOS Operating System (AGPL-3.0-or-later)
//! The riscv64 entropy source: Zkr read from the `riscv,isa` string, and
//! every status a `seed` read can carry.

use super::isa_parse::parse;
use super::riscv_seed::{word, Opst};

#[test]
fn zkr_is_read_only_as_a_whole_multi_letter_extension() {
    let cases: [(&[u8], bool); 10] = [
        (b"rv64imafdc\0", false),
        (b"rv64imafdc_zkr\0", true),
        (b"rv64imafdch_zicbom_zicboz_zkr_zkt\0", true),
        (b"rv64gc_zkr", true),
        (b"rv64imafdc_zkrx\0", false),
        (b"rv64imafdc_xzkr\0", false),
        (b"rv64imafdczkr\0", false),
        (b"rv64imafdc_zk\0", false),
        (b"\0", false),
        (b"rv64i_zkr\0trailing_zkr", true),
    ];
    for (s, want) in cases {
        assert_eq!(parse(s).zkr, want, "{:?}", String::from_utf8_lossy(s));
    }
    let g = parse(b"rv64gc_zkr\0");
    assert!(g.a && g.f && g.d && g.c && g.zkr, "the single letters still parse beside it");
}

#[test]
fn every_status_and_value_of_a_seed_read() {
    for opst in 0..4u64 {
        for bits in (0..=0xFFFFu64).step_by(257).chain([0, 0xFFFF]) {
            for reserved in [0u64, 0x3FFF << 16, 0xFFFF_FFFF << 32] {
                let (s, v) = word((opst << 30) | reserved | bits);
                let want = [Opst::Bist, Opst::Wait, Opst::Es16, Opst::Dead][opst as usize];
                assert_eq!(s, want, "{opst} {bits:#x} {reserved:#x}");
                assert_eq!(u64::from(v), bits);
            }
        }
    }
}
