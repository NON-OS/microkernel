// NONOS Operating System (AGPL-3.0-or-later)
//! A chain that names a trusted root as its issuer but was not signed by
//! it is refused, and the reason finder, which checks no signature, names
//! none of its other reasons for it: the page says the certificate did not
//! check out. A broken signature lower in the same chain reads the same.

use super::cert_message_vectors::message;
use super::der_build::tlv;
use crate::cert_issuer::cert_issuer;
use crate::cert_problem::{cert_problem, CertProblem};
use crate::cert_signature::cert_signature;
use crate::chain_walk::verify_chain;
use crate::der_tlv::der_tlv;
use crate::example_ca::EXAMPLE_CA;
use crate::example_leaf::EXAMPLE_LEAF;
use crate::roots::find_spki_by_subject;

const HOST: &[u8] = b"example.com";
/// Inside both certificates' windows.
const INSIDE: u64 = 20260920000000;

/// The store the walk anchors to, as nonos_tls embeds it.
static STORE: &[u8] = include_bytes!("../../../nonos_tls/src/roots/store.bin");

/// The subject name of the store's first root.
fn a_root_subject() -> &'static [u8] {
    let len = u16::from_le_bytes([STORE[4], STORE[5]]) as usize;
    &STORE[6..6 + len]
}

/// Where `inner`, a slice of `outer`, starts in it.
fn offset(outer: &[u8], inner: &[u8]) -> usize {
    inner.as_ptr() as usize - outer.as_ptr() as usize
}

/// `cert` with its issuer name replaced by `issuer`, its signature kept.
fn reissued(cert: &[u8], issuer: &[u8]) -> Vec<u8> {
    let (_, tbs_at, end) = der_tlv(cert, 0).expect("certificate");
    let (_, tbs, tbs_end) = der_tlv(cert, tbs_at).expect("tbs");
    let old = cert_issuer(cert).expect("issuer");
    let at = offset(cert, old);
    let body = [&cert[tbs..at], issuer, &cert[at + old.len()..tbs_end]].concat();
    tlv(0x30, &[tlv(0x30, &body), cert[tbs_end..end].to_vec()].concat())
}

/// `cert` with the last byte of its signature changed.
fn forged(cert: &[u8]) -> Vec<u8> {
    let sig = cert_signature(cert).expect("a signature");
    let mut out = cert.to_vec();
    out[offset(cert, sig) + sig.len() - 1] ^= 0x01;
    out
}

#[test]
fn the_issuer_named_is_a_root_the_store_knows() {
    let issuer = reissued(EXAMPLE_CA, a_root_subject());
    assert_eq!(cert_issuer(&issuer), Some(a_root_subject()));
    assert!(find_spki_by_subject(a_root_subject()).is_some());
}

#[test]
fn a_root_named_but_not_signing_is_refused_as_unverified() {
    let issuer = reissued(EXAMPLE_CA, a_root_subject());
    let body = message(&[EXAMPLE_LEAF, &issuer]);
    assert_eq!(verify_chain(&body, HOST, INSIDE), Ok(false), "a chain was forged");
    assert_eq!(cert_problem(&body, HOST, INSIDE), None, "worded as not verified");
}

#[test]
fn a_leaf_with_a_broken_signature_is_refused_as_unverified() {
    let issuer = reissued(EXAMPLE_CA, a_root_subject());
    let leaf = forged(EXAMPLE_LEAF);
    let body = message(&[&leaf, &issuer]);
    assert_eq!(verify_chain(&body, HOST, INSIDE), Ok(false));
    assert_eq!(cert_problem(&body, HOST, INSIDE), None);
}

#[test]
fn the_same_chain_for_another_name_is_named_a_mismatch() {
    let issuer = reissued(EXAMPLE_CA, a_root_subject());
    let body = message(&[EXAMPLE_LEAF, &issuer]);
    assert_eq!(verify_chain(&body, b"other.example", INSIDE), Ok(false));
    assert_eq!(cert_problem(&body, b"other.example", INSIDE), Some(CertProblem::NameMismatch));
}

#[test]
fn the_chain_as_issued_names_its_issuer_unknown() {
    let body = message(&[EXAMPLE_LEAF, EXAMPLE_CA]);
    assert_eq!(verify_chain(&body, HOST, INSIDE), Ok(false));
    assert_eq!(cert_problem(&body, HOST, INSIDE), Some(CertProblem::UnknownIssuer));
}
