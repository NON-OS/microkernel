// NONOS Operating System (AGPL-3.0-or-later)
//! The check that binds a TLS session to the relay the consensus named
//! (link/bind). A relay's TLS certificate is self-signed by design, so the
//! TLS layer vouches for nothing here: the link is accepted only when the
//! CERTS cell carries a signing key certified by that relay's identity and a
//! link key certified by the signing key for this very session, neither
//! expired. Each way a CERTS cell can fall short is refused, and named.

use nonos_ed25519::{sign, KeyPair};

use crate::crypto::sha256;
use crate::link::bind::bind;
use crate::link::bind::error::BindError;

/// Hours since the epoch at which the certificates below expire, and a time
/// in seconds an hour before that.
const EXPIRES_H: u32 = 500_000;
const NOW: u64 = (EXPIRES_H as u64 - 1) * 3_600;

/// The DER of the TLS certificate the relay presented, as far as the check
/// reads it: only its digest is compared.
const LEAF: &[u8] = b"the self-signed TLS certificate of this session";

fn key(seed: u8) -> KeyPair {
    KeyPair::from_seed([seed; 32])
}

/// One Ed25519 certificate (cert-spec 2.1): version 1, `kind`, expiry,
/// key type, the certified key, then a signed-with-key extension when
/// `named` holds one, signed by `by`.
fn cert(
    kind: u8,
    expires_h: u32,
    certified: &[u8; 32],
    named: Option<&[u8; 32]>,
    by: &KeyPair,
) -> Vec<u8> {
    let mut c = vec![1, kind];
    c.extend_from_slice(&expires_h.to_be_bytes());
    c.push(1);
    c.extend_from_slice(certified);
    match named {
        Some(k) => {
            c.push(1);
            c.extend_from_slice(&[0, 32, 4, 0]);
            c.extend_from_slice(k);
        }
        None => c.push(0),
    }
    let sig = sign(by, &c).to_bytes();
    c.extend_from_slice(&sig);
    c
}

/// A CERTS cell body holding `certs` as (type, body).
fn cell(certs: &[(u8, Vec<u8>)]) -> Vec<u8> {
    let mut out = vec![certs.len() as u8];
    for (kind, body) in certs {
        out.push(*kind);
        out.extend_from_slice(&(body.len() as u16).to_be_bytes());
        out.extend_from_slice(body);
    }
    out
}

/// The chain an honest relay with identity `id` and signing key `s` sends
/// for the session whose certificate is `leaf`.
fn honest(id: &KeyPair, s: &KeyPair, leaf: &[u8], expires_h: u32) -> Vec<u8> {
    let digest = sha256(leaf).expect("digest");
    cell(&[
        (4, cert(4, expires_h, &s.public, Some(&id.public), id)),
        (5, cert(5, expires_h, &digest, None, s)),
    ])
}

#[test]
fn the_relay_the_consensus_named_is_accepted() {
    let (id, s) = (key(1), key(2));
    assert_eq!(bind(&honest(&id, &s, LEAF, EXPIRES_H), LEAF, &id.public, NOW), Ok(()));
}

#[test]
fn another_relay_is_refused_even_with_a_whole_chain_of_its_own() {
    let (id, s, named) = (key(1), key(2), key(9));
    let certs = honest(&id, &s, LEAF, EXPIRES_H);
    assert_eq!(bind(&certs, LEAF, &named.public, NOW), Err(BindError::WrongIdentity));
}

#[test]
fn a_chain_for_another_tls_session_is_refused() {
    let (id, s) = (key(1), key(2));
    let certs = honest(&id, &s, b"a session someone else opened", EXPIRES_H);
    assert_eq!(bind(&certs, LEAF, &id.public, NOW), Err(BindError::WrongSession));
}

#[test]
fn an_expired_certificate_is_refused() {
    let (id, s) = (key(1), key(2));
    let digest = sha256(LEAF).expect("digest");
    let past = EXPIRES_H - 2;
    let old_signing = cell(&[
        (4, cert(4, past, &s.public, Some(&id.public), &id)),
        (5, cert(5, EXPIRES_H, &digest, None, &s)),
    ]);
    let old_link = cell(&[
        (4, cert(4, EXPIRES_H, &s.public, Some(&id.public), &id)),
        (5, cert(5, past, &digest, None, &s)),
    ]);
    for certs in [old_signing, old_link] {
        assert_eq!(bind(&certs, LEAF, &id.public, NOW), Err(BindError::Expired));
    }
}

/*
 * A forger who knows the identity it must claim writes it into the
 * extension and signs with a key of its own: the signature does not verify
 * under the identity it names. Nor does a link certificate signed by any key
 * but the certified signing key.
 */
#[test]
fn a_certificate_signed_by_any_other_key_is_refused() {
    let (id, s, forger) = (key(1), key(2), key(7));
    let digest = sha256(LEAF).expect("digest");
    let forged_signing = cell(&[
        (4, cert(4, EXPIRES_H, &s.public, Some(&id.public), &forger)),
        (5, cert(5, EXPIRES_H, &digest, None, &s)),
    ]);
    let forged_link = cell(&[
        (4, cert(4, EXPIRES_H, &s.public, Some(&id.public), &id)),
        (5, cert(5, EXPIRES_H, &digest, None, &forger)),
    ]);
    for certs in [forged_signing, forged_link] {
        assert_eq!(bind(&certs, LEAF, &id.public, NOW), Err(BindError::BadSignature));
    }
}

#[test]
fn a_chain_with_a_certificate_missing_is_refused() {
    let (id, s) = (key(1), key(2));
    let digest = sha256(LEAF).expect("digest");
    let signing = cert(4, EXPIRES_H, &s.public, Some(&id.public), &id);
    let link = cert(5, EXPIRES_H, &digest, None, &s);
    let unnamed = cert(4, EXPIRES_H, &s.public, None, &id);
    let cases = [
        (cell(&[(5, link.clone())]), BindError::MissingSigningCert),
        (cell(&[(4, signing)]), BindError::MissingLinkCert),
        (cell(&[(4, unnamed), (5, link)]), BindError::MissingSigningCert),
        (cell(&[]), BindError::MissingSigningCert),
    ];
    for (certs, want) in cases {
        assert_eq!(bind(&certs, LEAF, &id.public, NOW), Err(want));
    }
}

#[test]
fn a_cell_cut_short_is_refused_at_every_length() {
    let (id, s) = (key(1), key(2));
    let certs = honest(&id, &s, LEAF, EXPIRES_H);
    for n in 0..certs.len() {
        assert!(bind(&certs[..n], LEAF, &id.public, NOW).is_err(), "{n} bytes");
    }
}
