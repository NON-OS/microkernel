// NONOS Operating System (AGPL-3.0-or-later)
//! Fixtures the kernel_check_tests parts share.

use super::*;

/// kernel, the bundle, an optional proof, then the 64-byte footer.
pub(super) fn image(
    k: &Keys,
    kernel: &[u8],
    proof: Option<&[u8]>,
    rollback: u32,
) -> (Vec<u8>, Layout) {
    let hash = blake3::hash(kernel);
    let mut msg = [0u8; 36];
    msg[..32].copy_from_slice(hash.as_bytes());
    msg[32..].copy_from_slice(&rollback.to_le_bytes());
    let mut bundle = Vec::new();
    bundle.extend_from_slice(&BUNDLE_MAGIC);
    bundle.extend_from_slice(&k.ed_id);
    bundle.extend_from_slice(&k.ed.sign(&msg).to_bytes());
    bundle.extend_from_slice(&mldsa65_id(&k.pq_pub));
    bundle.extend_from_slice(&nonos_mldsa65::sign(&k.pq, &msg, &mut stream(99)).unwrap());
    assert_eq!(bundle.len(), 3445);
    let mut out = kernel.to_vec();
    let sig = (out.len(), bundle.len());
    out.extend_from_slice(&bundle);
    let proof_at = (out.len(), proof.map_or(0, <[u8]>::len));
    if let Some(p) = proof {
        out.extend_from_slice(p);
    }
    let total = out.len() + 64;
    let mut f = [0u8; 64];
    f[..8].copy_from_slice(b"NONOSIMG");
    f[8..10].copy_from_slice(&1u16.to_le_bytes());
    f[10..12].copy_from_slice(&u16::from(proof.is_some()).to_le_bytes());
    f[12] = 1;
    f[13] = 2;
    f[16..24].copy_from_slice(&(total as u64).to_le_bytes());
    for (at, v) in
        [(24, 0), (28, kernel.len()), (32, sig.0), (36, sig.1), (40, proof_at.0), (44, proof_at.1)]
    {
        f[at..at + 4].copy_from_slice(&(v as u32).to_le_bytes());
    }
    f[56..60].copy_from_slice(&rollback.to_le_bytes());
    out.extend_from_slice(&f);
    (out, Layout { kernel: (0, kernel.len()), sig, proof: proof_at })
}

pub(super) fn proof() -> Vec<u8> {
    let mut p = nonos_attest_path::MAGIC_V4.to_vec();
    p.extend_from_slice(&[0x5a; 200]);
    p
}
